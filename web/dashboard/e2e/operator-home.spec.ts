import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import HOME_DOC from '../src/lib/screens/operator-home.json' with { type: 'json' };
import { HOME } from '../src/lib/messages/home';
import { expect, MODES, open, SIZES, test, type Mode } from './fixtures';
import { asked, CONTROL_ROOM, mock, mockMessage, READ_PATHS, type View } from './operatorHomeMock';
import { mock as mockOverview } from './overviewMock';

/**
 * The operator home (#804, step 1): the control room's first screen, drawn
 * from its screen document, with something in every block and on its first
 * day, at 360/1280 x light/dark, axe clean. Then who gets it: a customer's
 * site keeps its home and asks none of the operator home's reads. The API
 * is mocked here, on top of `fixtures.ts` (its clock is 17 Azar 1405).
 */
const SECTIONS = HOME_DOC.root.children[0].children.flatMap((row) => row.children).map((s) => ({
	title: HOME.sections[s.props.title.slice('text:home.sections.'.length) as keyof typeof HOME.sections],
	href: s.props.href
}));

const region = (page: Page, i: number) => page.getByRole('region', { name: SECTIONS[i].title, exact: true });

/** The four blocks are there and none of them is still waiting for its read. */
async function settled(page: Page) {
	for (let i = 0; i < SECTIONS.length; i++) await expect(region(page, i)).toBeVisible();
	await expect(page.locator('#main [aria-busy="true"]')).toHaveCount(0);
}

async function show(page: Page, view: View, mode: Mode, path = '/') {
	await mock(page, view);
	await open(page, path, mode);
	await settled(page);
}

for (const mode of MODES) {
	test(`operator home accept question 360 ${mode}`, async ({ page, external }) => {
		void external;
		await page.setViewportSize(SIZES[0]);
		await show(page, 'loaded', mode);
		await page.getByRole('button', { name: 'تأیید demo-lab' }).click();
		await expect(page.getByRole('dialog')).toBeVisible();
		await expect(page).toHaveScreenshot(`operator-home-accept-360-${mode}.png`);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

for (const mode of MODES) {
	test(`operator home with a visitor's message 360 ${mode}`, async ({ page, external }) => {
		void external;
		await page.setViewportSize(SIZES[0]);
		await mockMessage(page);
		await show(page, 'loaded', mode);
		await expect(page.getByRole('link', { name: 'ساخت دمو برای مریم رضایی' })).toHaveAttribute('href', '/admin/fleet/requests?lead=L1');
		await expect(page).toHaveScreenshot(`operator-home-message-360-${mode}.png`);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('a site request that waits is counted as a decision and linked', async ({ page, external }) => {
	void external;
	await show(page, 'loaded', 'light');
	const link = region(page, 0).getByRole('link', { name: 'کلینیک لبخند' });
	await expect(link).toHaveAttribute('href', '/admin/fleet/requests?request=r1');
	await link.click();
	await expect(page.locator('#request-r1')).toHaveAttribute('aria-current', 'true');
});

test('the document has the four blocks, in the order the screen opens on', () => {
	expect(SECTIONS.map((s) => s.href)).toEqual(['/inbox', '/fleet', '/fleet/requests', '/usage']);
});

for (const view of ['loaded', 'empty'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`operator home ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`operator-home${view === 'empty' ? '-empty' : ''}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: operator home ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('the operator home is Persian, right to left, with Jalali dates', async ({ page, external }) => {
	void external;
	await show(page, 'loaded', 'light');
	await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
	await expect(page.locator('html')).toHaveAttribute('lang', 'fa');
	const main = page.locator('#main');
	await expect(main).toContainText('۱۴۰۵');
	await expect(main).not.toContainText('2026');
	// ages, counts and amounts in Persian digits
	await expect(region(page, 1)).toContainText('۲ دقیقه پیش');
	await expect(region(page, 1)).toContainText('۳ سایت، ۱ آماده نیست');
	await expect(region(page, 3)).toContainText('۱٬۸۵۰٬۰۰۰ ریال');
	// a host name, a domain and a site name are drawn left to right inside their row
	for (const [i, name] of [
		[1, 'mizban-1'],
		[1, 'noor.example.ir'],
		[2, 'demo-lab']
	] as const) {
		await expect(region(page, i).getByText(name, { exact: true }).first()).toHaveAttribute('dir', 'ltr');
	}
});

test('each block shows what its own screen would, and no more', async ({ page, external }) => {
	void external;
	await show(page, 'loaded', 'light');
	// what waits: the site request that waits, then the three items in the route's order, the one from outside content marked
	const waiting = region(page, 0).getByRole('listitem');
	await expect(waiting).toHaveCount(4);
	await expect(waiting.nth(3)).toContainText('از محتوای بیرونی');
	// hosts first, then sites: the one that is not ready, the one nobody can vouch for, the ready ones
	const fleet = region(page, 1).getByRole('listitem');
	await expect(fleet).toHaveCount(6);
	await expect(fleet.nth(0)).toContainText('سالم');
	await expect(fleet.nth(1)).toContainText('دسترس‌ناپذیر');
	await expect(fleet.nth(2)).toContainText('noor.example.ir');
	await expect(fleet.nth(2)).toContainText('آماده نیست');
	await expect(fleet.nth(3)).toContainText('rose.example.ir');
	await expect(fleet.nth(3)).toContainText('نامعلوم');
	// requests in progress: the one that waits for accept first; the ready one is not here
	const requests = region(page, 2).getByRole('listitem');
	await expect(requests).toHaveCount(4);
	await expect(requests.nth(0)).toContainText('demo-lab');
	await expect(requests.nth(0)).toContainText('در انتظار تأیید');
	await expect(region(page, 2)).not.toContainText('demo-sina');
	// a request's phone and city are nowhere on the screen
	const main = page.locator('#main');
	await expect(main).not.toContainText('09121234567');
	await expect(main).not.toContainText('۰۹۱۲۱۲۳۴۵۶۷');
	await expect(main).not.toContainText('شیراز');
	// money: three figures
	await expect(region(page, 3).getByRole('article')).toHaveCount(3);
});

test('each block links to its full screen, in order, from the keyboard', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'loaded', 'light');
	for (let i = 0; i < SECTIONS.length; i++) {
		await expect(region(page, i).getByRole('link').first()).toHaveAttribute('href', `/admin${SECTIONS[i].href}`);
	}
	// Tab from the top of the content reaches the four links in the document's order.
	await page.locator('#main h1').evaluate((h) => {
		(h as HTMLElement).tabIndex = -1;
		(h as HTMLElement).focus();
	});
	const reached: string[] = [];
	for (let i = 0; i < 40 && reached.length < SECTIONS.length; i++) {
		await page.keyboard.press('Tab');
		const href = await page.evaluate(() => {
			const el = document.activeElement;
			const href = el instanceof HTMLAnchorElement && el.closest('.view-section') ? el.getAttribute('href') : null;
			// a row's own link is not the block's
			return href?.includes('?') ? null : href;
		});
		if (href) reached.push(href);
	}
	expect(reached).toEqual(SECTIONS.map((s) => `/admin${s.href}`));
	// and Enter on the last one opens the usage screen
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/admin\/usage$/);
});

test('every control is at least 44 px tall at 360 px', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await show(page, 'loaded', 'light');
	const small = await page.evaluate(() =>
		[...document.querySelectorAll('#main :is(button, a, input:not([type=checkbox]), [role=switch], [role=tab], [role=combobox])')]
			.filter((el) => (el as HTMLElement).offsetParent !== null)
			.filter((el) => !el.closest('p')) // inline links in running text are exempt (WCAG 2.5.8)
			.map((el) => ({ el: el.textContent?.trim().slice(0, 40), h: el.getBoundingClientRect().height }))
			.filter((x) => x.h < 44)
	);
	expect(small).toEqual([]);
	// nothing is wider than the phone
	expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
});

test('a block that cannot be read says so and the others still show', async ({ page, external }) => {
	void external;
	await mock(page, 'loaded');
	await page.route('**/v1/reads/kernel.wallet', (route) =>
		route.fulfill({ status: 403, json: { status: 403, title: 'forbidden', detail: 'you do not have permission', code: 'auth.forbidden' } })
	);
	await open(page, '/', 'light');
	await settled(page);
	const alerts = page.locator('#main').getByRole('alert');
	await expect(alerts).toHaveCount(1);
	await expect(region(page, 3).getByRole('alert')).toContainText('اجازه‌ی این کار را ندارید.');
	await expect(region(page, 3)).not.toContainText('you do not have permission');
	await expect(region(page, 3).getByRole('link')).toHaveAttribute('href', '/admin/usage');
	for (const i of [0, 1, 2]) await expect(region(page, i).getByRole('listitem').first()).toBeVisible();
});

test('refresh asks every route again', async ({ page, external }) => {
	void external;
	await show(page, 'loaded', 'light');
	const paths = asked(page);
	await page.getByRole('button', { name: 'تازه‌سازی' }).click();
	await settled(page);
	await expect.poll(() => READ_PATHS.map((p) => paths.filter((x) => x === p).length)).toEqual(READ_PATHS.map(() => 1));
});

test('the header leads to the overview of this site, which keeps its own address', async ({ page, external }) => {
	void external;
	await mockOverview(page);
	await show(page, 'loaded', 'light');
	await page.getByRole('link', { name: 'وضعیت همین سایت' }).first().click();
	await expect(page).toHaveURL(/\/admin\/overview$/);
	await expect(page.getByTestId('services')).toBeVisible();
	await expect(page.getByRole('region', { name: SECTIONS[0].title, exact: true })).toHaveCount(0);
});

test('the control address draws the same screen on the control room', async ({ page, external }) => {
	void external;
	await show(page, 'loaded', 'light', '/control');
	await expect(page.getByRole('heading', { level: 1, name: 'اتاق کنترل' })).toBeVisible();
	await expect(region(page, 0).getByRole('listitem')).toHaveCount(4);
});

test('on a customer site the home address is the site overview and the home asks nothing', async ({ page, external }) => {
	void external;
	// The fixture's own `/v1/site/info`: no `control_room`. The person holds every permission.
	await mockOverview(page);
	const paths = asked(page);
	await open(page, '/', 'light');
	await expect(page.getByTestId('services')).toBeVisible();
	await expect(page.getByTestId('today')).toContainText('۵۷');
	await expect(page.getByRole('heading', { level: 1, name: 'اتاق کنترل' })).toHaveCount(0);
	for (const p of ['/v1/inbox', '/v1/fleet/status', '/v1/entities/fleet_site_request']) expect(paths, p).not.toContain(p);
	// and the menu offers neither the operator home nor a second entry for the overview
	await page.setViewportSize({ width: 1280, height: 860 });
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('link', { name: 'خانه' })).toHaveAttribute('href', '/admin/');
	for (const name of ['وضعیت همین سایت', 'اتاق کنترل']) await expect(nav.locator('a', { hasText: name })).toHaveCount(0);
});

test('on a customer site the control address says the screen is not here and asks none of its reads', async ({ page, external }) => {
	void external;
	const paths = asked(page);
	await open(page, '/control', 'light');
	await expect(page.locator('#main')).toContainText('این صفحه فقط در اتاق کنترل است');
	await expect(page.getByRole('heading', { level: 1, name: 'اتاق کنترل' })).toHaveCount(0);
	for (let i = 0; i < SECTIONS.length; i++) await expect(region(page, i)).toHaveCount(0);
	for (const p of READ_PATHS) expect(paths, p).not.toContain(p);
});

test('without fleet:read the control room shows the site overview', async ({ page, external }) => {
	void external;
	await mock(page, 'loaded');
	await mockOverview(page);
	await page.route('**/v1/site/info', (route) => route.fulfill({ json: CONTROL_ROOM }));
	await page.route('**/v1/auth/me', (route) => route.fulfill({ json: { sub: 'u2', username: 'editor', perms: ['page:*'] } }));
	const paths = asked(page);
	await open(page, '/', 'light');
	await expect(page.getByTestId('services')).toBeVisible();
	await expect(page.getByRole('heading', { level: 1, name: 'اتاق کنترل' })).toHaveCount(0);
	for (const p of ['/v1/inbox', '/v1/fleet/status', '/v1/entities/fleet_site_request']) expect(paths, p).not.toContain(p);
	// the control address is not for this person either
	await page.goto('/admin/control');
	await expect(page.locator('#main')).toContainText('این صفحه فقط در اتاق کنترل است');
	for (const p of ['/v1/inbox', '/v1/fleet/status', '/v1/entities/fleet_site_request']) expect(paths, p).not.toContain(p);
});
