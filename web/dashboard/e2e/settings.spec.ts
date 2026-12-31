import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, NOW, open, SIZES, test } from './fixtures';
import { fileURLToPath } from 'node:url';
import FIXTURE from './fixtures/settings.json' with { type: 'json' };
import PREVIEW from './fixtures/preview.json' with { type: 'json' };

/**
 * Settings on the kit (#107): every kernel settings group screenshotted at
 * 360/1280 × light/dark and axe clean; the theme form walked by keyboard
 * with its live preview following; no English enum value on screen. The
 * schema and the derivation answers are the server's own
 * (`e2e/fixtures/settings.json`, written by `cargo test -p karb-engine
 * --test settings_form`), and so is the preview frame's page
 * (`e2e/fixtures/preview.json`, written by `cargo test -p karb-server
 * --test theme_preview`), drawn with the theme's own font and icons.
 */
const GROUPS = ['site', 'theme', 'brain', 'ai', 'notify'] as const;

const VALUES: Record<string, Record<string, unknown>> = {
	...FIXTURE.defaults,
	site: { ...FIXTURE.defaults.site, name: 'دفتر حسابداری نمونه', tagline: 'حساب‌وکتاب روشن، خیال آسوده' },
	brain: {
		...FIXTURE.defaults.brain,
		name: 'دفتر حسابداری نمونه',
		industry: 'حسابداری و مالیات',
		area: 'تهران',
		hours: 'شنبه تا چهارشنبه، ۹ تا ۱۷',
		services: [{ name: 'تنظیم اظهارنامه', price: 'از ۵ میلیون تومان', note: null }],
		faqs: [{ q: 'آیا حضوری مراجعه کنم؟', a: 'نه، همه‌چیز آنلاین انجام می‌شود.' }]
	},
	// What a live site stores: a hand-made menu, a footer link, the eNamad
	// seal and the developer credit hidden; the header button left empty.
	chrome: {
		...FIXTURE.defaults.chrome,
		menu: [
			{ label: 'خدمات', href: '/services' },
			{ label: 'تماس', href: '/contact' }
		],
		footer_note: 'همهٔ حقوق محفوظ است.',
		footer_links: [{ label: 'قوانین', href: '/terms' }],
		footer_enamad_id: '123456',
		footer_enamad_code: 'AbCdEf0123456789XyZ',
		footer_credit_hidden: true
	}
};

type Derive = (typeof FIXTURE.derive)['orosi'];
type Preview = (typeof PREVIEW)['orosi'];

/** The public theme's static files, served where the preview page asks for them. */
const THEME_STATIC = fileURLToPath(new URL('../../../themes/default/static/', import.meta.url));

async function mock(page: Page, derived: Record<string, unknown>[] = [], previewed: Record<string, unknown>[] = []) {
	await page.route('**/v1/schema', (route) => route.fulfill({ json: FIXTURE.schema }));
	await page.route('**/v1/settings/*', (route) => {
		const g = new URL(route.request().url()).pathname.split('/').pop()!;
		if (route.request().method() === 'PUT') return route.fulfill({ json: { version: 2 } });
		return g in VALUES ? route.fulfill({ json: { value: VALUES[g], version: 1 } }) : route.fulfill({ status: 404, json: { title: 'x', detail: g } });
	});
	await page.route('**/v1/theme/derive', (route) => {
		const body = route.request().postDataJSON() as Record<string, unknown>;
		derived.push(body);
		const d = (FIXTURE.derive as Record<string, Derive>)[String(body.preset)];
		return route.fulfill({ json: d });
	});
	await page.route('**/v1/theme/preview', (route) => {
		const body = route.request().postDataJSON() as { theme?: { preset?: string }; site?: { name?: string } };
		previewed.push(body);
		const p = (PREVIEW as Record<string, Preview>)[body.theme?.preset ?? 'orosi'] ?? PREVIEW.orosi;
		// The site screen previews its unsaved name: the fixture page carries the default one.
		const html = body.site?.name ? p.html.replaceAll('سایت من', body.site.name) : p.html;
		return route.fulfill({ json: { ...p, html } });
	});
	await page.route(
		(url) => url.hostname === 'localhost' && url.pathname.startsWith('/static/'),
		(route) => route.fulfill({ path: THEME_STATIC + new URL(route.request().url()).pathname.slice('/static/'.length) })
	);
	await page.route('**/v1/commands/notify.link_code', (route) =>
		route.fulfill({ json: { code: '482913', expires_at: new Date(NOW.getTime() + 600_000).toISOString() } })
	);
}

/** Pick an option of a kit select by keyboard: open, arrow to it, Enter. */
async function choose(page: Page, id: string, label: string) {
	await page.locator(`#${id}`).focus();
	await page.keyboard.press('Enter');
	const highlighted = page.locator('[role="option"][data-highlighted]');
	await expect(highlighted).toHaveCount(1);
	await page.keyboard.press('Home');
	for (let i = 0; i < 10 && !((await highlighted.textContent().catch(() => '')) ?? '').includes(label); i++)
		await page.keyboard.press('ArrowDown');
	await expect(highlighted).toContainText(label);
	await page.keyboard.press('Enter');
	await expect(page.locator(`#${id}`)).toContainText(label);
}

/** The preview frame's page (theme and site screens). */
const frame = (page: Page) => page.frameLocator('iframe[data-preview-mode]').locator('html');

/** A read inside the preview frame that may land while the preview redraws the
 * page (a new preset, the dark switch). Such a read gets `undefined`, so the
 * `expect.poll` around it asks again instead of failing (#224); any other error
 * still fails the test. */
const REDRAW = /Execution context was destroyed|Frame was detached|navigation/i;
async function whileRedrawing<T>(read: () => Promise<T>): Promise<T | undefined> {
	try {
		return await read();
	} catch (e) {
		if (REDRAW.test(String(e))) return undefined;
		throw e;
	}
}

/** Wait until the screen (and on the theme and site screens, the preview page with its font) has settled. */
async function settle(page: Page, group: string) {
	await page.waitForSelector('form.schema-form');
	if (group === 'theme' || group === 'site') {
		await page.waitForSelector('iframe[data-preview-mode]');
		await frame(page).locator('nav').first().waitFor();
		await expect.poll(() => whileRedrawing(() => frame(page).evaluate(() => document.fonts.ready.then(() => true)))).toBe(true);
	}
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
}

for (const group of GROUPS) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`settings ${group} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await mock(page);
				await page.setViewportSize(size);
				await open(page, `/settings/${group}`, mode);
				await settle(page, group);
				await expect(page).toHaveScreenshot(`settings-${group}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: settings/${group} ${mode}`, async ({ page, external }) => {
			void external;
			await mock(page);
			await open(page, `/settings/${group}`, mode);
			await settle(page, group);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

/**
 * Every group the server lists renders its form (not the loading
 * placeholder) with no page error: with realistic values, and with stored
 * objects that lack fields. A group stores what was last saved, so a field
 * added since (eNamad in #119, the credit flag in #132) is absent from it;
 * the chrome page hung on its skeletons in production for exactly that.
 */
test('every settings group renders its form, with full and with older stored values', async ({ page, external }) => {
	void external;
	const errors: string[] = [];
	page.on('pageerror', (e) => errors.push(e.message));
	// The preview frame is sandboxed without scripts; the only script it is
	// offered is the test's own init script (`open` adds one to every frame).
	const harness = (m: { text(): string; location(): { url: string } }) =>
		m.location().url === 'about:srcdoc' && m.text().startsWith('Blocked script execution');
	page.on('console', (m) => void (m.type() === 'error' && !harness(m) && errors.push(m.text())));
	await mock(page);
	const groups = FIXTURE.schema.groups.map((g) => g.group);
	expect(groups).toContain('chrome');
	const full = { ...VALUES };
	// chrome as saved before #132: the eNamad seal set, no credit flag yet
	const older: Record<string, Record<string, unknown>> = {
		chrome: { footer_enamad_id: '123456', footer_enamad_code: 'AbCdEf0123456789XyZ', menu: [{ label: 'خدمات', href: '/services' }] }
	};
	const cases: [string, Record<string, Record<string, unknown>>][] = [
		['full', full],
		['older', older],
		['empty', Object.fromEntries(groups.map((g) => [g, {}]))]
	];
	try {
		for (const [name, stored] of cases) {
			for (const group of groups) {
				if (!(group in stored)) continue;
				expect(Object.keys(full), `${group} has test data`).toContain(group);
				VALUES[group] = stored[group];
				await open(page, `/settings/${group}`, 'light');
				await expect(page.locator('form.schema-form'), `${name} ${group}`).toBeVisible();
				await expect(page.locator('[aria-busy="true"]'), `${name} ${group}`).toHaveCount(0);
				expect(errors, `${name} ${group}`).toEqual([]);
			}
			Object.assign(VALUES, full);
		}
		for (const stored of [full, older]) {
			VALUES.chrome = stored.chrome;
			await open(page, '/settings/chrome', 'light');
			await expect(page.getByLabel('شناسهٔ نماد اعتماد (اینماد)')).toHaveValue('123456');
			await expect(page.getByLabel('کد نماد اعتماد')).toHaveValue('AbCdEf0123456789XyZ');
			await expect(page.getByLabel('عنوان').first()).toHaveValue('خدمات');
		}
		await expect(page.locator('#f-footer_credit_hidden')).toHaveAttribute('aria-checked', 'false');
	} finally {
		Object.assign(VALUES, full);
	}
});

test('theme custom brand with colours, 360 light', async ({ page, external }) => {
	void external;
	VALUES.theme = { ...FIXTURE.defaults.theme, preset: 'custom' };
	try {
		await mock(page);
		await page.setViewportSize(SIZES[0]);
		await open(page, '/settings/theme', 'light');
		await settle(page, 'theme');
		await expect(page.getByLabel('رنگ اصلی', { exact: true })).toHaveValue('#16235A');
		await expect(page).toHaveScreenshot('settings-theme-custom-360-light.png', { fullPage: true });
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	} finally {
		VALUES.theme = FIXTURE.defaults.theme;
	}
});

test('no English enum value is shown on any settings screen', async ({ page, external }) => {
	void external;
	await mock(page);
	const english = new Set<string>();
	for (const g of FIXTURE.schema.groups)
		for (const f of Object.values(g.schema.properties as Record<string, { enum?: string[] }>)) for (const v of f.enum ?? []) english.add(v);
	for (const group of GROUPS) {
		await open(page, `/settings/${group}`, 'light');
		await settle(page, group);
		// open every group (the palette's selects sit in closed ones), then every select, so its options are on screen too
		await page.locator('form.schema-form details.group').evaluateAll((all) => all.forEach((d) => ((d as HTMLDetailsElement).open = true)));
		for (const trigger of await page.locator('form.schema-form [data-select-trigger]').all()) {
			await trigger.click();
			const text = await page.locator('body').innerText();
			for (const v of english) expect(text, `${group}: ${v}`).not.toMatch(new RegExp(`(^|[^a-z-])${v}([^a-z-]|$)`));
			await page.keyboard.press('Escape');
		}
		const text = await page.locator('main').innerText();
		for (const v of english) expect(text, `${group}: ${v}`).not.toMatch(new RegExp(`(^|[^a-z-])${v}([^a-z-]|$)`));
		await expect(page.getByText('نسخهٔ طراحی')).toHaveCount(0);
	}
});

test('theme form by keyboard: the preview follows each change; custom shows the colours', async ({ page, external }) => {
	void external;
	const derived: Record<string, unknown>[] = [];
	const previewed: Record<string, unknown>[] = [];
	await mock(page, derived, previewed);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/settings/theme', 'light');
	await settle(page, 'theme');
	// The brand colour the site's own page is drawn with, in the frame.
	const brand = () =>
		whileRedrawing(() => frame(page).evaluate((el) => getComputedStyle(el).getPropertyValue('--color-text-brand').trim().toLowerCase()));
	await expect.poll(brand).toBe(FIXTURE.derive.orosi.modes.light['color.text.brand']);
	await expect(page.getByLabel('رنگ اصلی', { exact: true })).toHaveCount(0);

	// preset → فیروزه, from the keyboard
	const preset = page.locator('#f-preset');
	await choose(page, 'f-preset', 'فیروزه (سبزآبی)');
	await expect.poll(brand).toBe(FIXTURE.derive.firouzeh.modes.light['color.text.brand']);
	expect(derived.at(-1)).toMatchObject({ preset: 'firouzeh', derivation_version: 1 });
	expect(previewed.at(-1)).toMatchObject({ theme: { preset: 'firouzeh' }, page: 'home' });

	// The dark switch redraws the same page in dark mode.
	await page.getByRole('button', { name: 'تیره', exact: true }).click();
	await expect(page.locator('iframe[data-preview-mode="dark"]')).toHaveCount(1);
	await page.getByRole('button', { name: 'روشن', exact: true }).click();

	// Tab moves on to the look, then the type pair (the colour fields are not there)
	await preset.focus();
	await page.keyboard.press('Tab');
	await expect(page.locator('#f-look')).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.locator('#f-type_pair')).toBeFocused();

	// density → جمع‌وجور: the draft sent to the derivation follows
	await choose(page, 'f-density', 'جمع‌وجور');
	await expect.poll(() => derived.at(-1)?.density).toBe('compact');
	await expect.poll(() => (previewed.at(-1)?.theme as Record<string, unknown>)?.density).toBe('compact');

	// custom → the main colour, then the accent, follow the preset
	await choose(page, 'f-preset', 'رنگ‌های خودم');
	await preset.focus();
	await page.keyboard.press('Tab');
	await expect(page.locator('#f-primary-pick')).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.locator('#f-primary')).toBeFocused();
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	await expect(page.locator('#f-accent')).toBeFocused();
	await expect.poll(() => derived.at(-1)?.preset).toBe('custom');

	// save goes through settings, with the hidden version kept
	let saved: Record<string, unknown> | undefined;
	await page.route('**/v1/settings/theme', (route) => {
		if (route.request().method() !== 'PUT') return route.fallback();
		saved = route.request().postDataJSON();
		return route.fulfill({ json: { version: 2 } });
	});
	await page.getByRole('button', { name: 'ذخیره' }).focus();
	await page.keyboard.press('Enter');
	await expect(page.getByText('ذخیره شد')).toBeVisible();
	expect(saved).toMatchObject({ version: 1, value: { preset: 'custom', density: 'compact', derivation_version: 1 } });
});

test('theme: own sizes are a closed group that opens and keeps its values', async ({ page, external }) => {
	void external;
	const derived: Record<string, unknown>[] = [];
	await mock(page, derived);
	await open(page, '/settings/theme', 'light');
	await settle(page, 'theme');
	const group = page.locator('details[data-group="scales"]');
	const summary = group.locator(':scope > summary');
	await expect(summary).toHaveText('اندازه‌های خود سایت');
	await expect(group).not.toHaveAttribute('open');
	await summary.click();
	await expect(group).toHaveAttribute('open');
	await group.locator('details[data-group="space"] > summary').click();
	const m = page.locator('#f-scales-f-space-f-m');
	await m.fill('۱٫۱۲۵');
	await m.blur();
	await expect.poll(() => ((derived.at(-1)?.scales as Record<string, Record<string, unknown>>)?.space ?? {}).m).toBe(1.125);
	// Closing and opening the group keeps what was typed.
	await summary.click();
	await expect(group).not.toHaveAttribute('open');
	await summary.click();
	await expect(m).toHaveValue('۱٫۱۲۵');
	let saved: { value?: { scales?: { space?: Record<string, unknown> } } } | undefined;
	await page.route('**/v1/settings/theme', (route) => {
		if (route.request().method() !== 'PUT') return route.fallback();
		saved = route.request().postDataJSON();
		return route.fulfill({ json: { version: 2 } });
	});
	await page.getByRole('button', { name: 'ذخیره' }).click();
	await expect(page.getByText('ذخیره شد')).toBeVisible();
	expect(saved?.value?.scales?.space?.m).toBe(1.125);
});

test('notifications: get a connection code, see it with copy and the time left', async ({ page, external }) => {
	void external;
	await mock(page);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/settings/notify', 'light');
	await settle(page, 'notify');
	await page.getByRole('button', { name: 'دریافت کد اتصال' }).click();
	await expect(page.getByLabel('کد اتصال')).toHaveText('482913');
	await expect(page.getByRole('button', { name: 'کپی کد' })).toBeVisible();
	await expect(page.getByText('۱۰:۰۰')).toBeVisible();
	await expect(page).toHaveScreenshot('settings-notify-code-1280-light.png', { fullPage: true });
});

test('notifications without the site\'s own Bale bot: say where alerts come from, no code, the SMS mobile stays', async ({ page, external }) => {
	void external;
	await mock(page);
	await page.route('**/v1/site/info', (route) =>
		route.fulfill({ json: { site_name: 'کافه نمونه', operator_name: 'ارائه‌دهندهٔ سرویس', bale_bot: false, currency: 'IRR' } })
	);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/settings/notify', 'light');
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
	await expect(page.getByRole('button', { name: 'دریافت کد اتصال' })).toHaveCount(0);
	await expect(page.getByText('گفتگوی بله')).toHaveCount(0);
	await expect(page.getByLabel('موبایل برای اعلان پیامکی')).toBeVisible();
	await expect(page.getByRole('button', { name: 'ذخیره' })).toBeVisible();
	await expect(page.getByRole('link', { name: 'رفتن به «حساب»' })).toBeVisible();
	await expect(page).toHaveScreenshot('settings-notify-official-1280-light.png', { fullPage: true });
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});
