import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser } from '@playwright/test';

/**
 * The grouped footer (the `footer` settings, #670), on the dental pack, with a
 * long business name: every group filled, and only a phone number. Its own
 * site (port 4314): the other specs must never see it.
 */
const ORIGIN = 'http://127.0.0.1:4314';
const NAME = 'کلینیک تخصصی دندان‌پزشکی و ایمپلنت دکتر سید محمدرضا حسینی‌نژاد شیرازی';

const FULL = {
	groups: true,
	address: 'شیراز، خیابان ملاصدرا، کوچهٔ دوازدهم، ساختمان پزشکان نیکان، طبقهٔ سوم، واحد ۳۰۵',
	phone: '071 3200 0000',
	hours: [
		{ days: 'شنبه تا چهارشنبه', hours: '۹ تا ۱۳ و ۱۶ تا ۲۰' },
		{ days: 'پنجشنبه', hours: '۹ تا ۱۳' }
	],
	link_groups: [
		{ title: 'بیماران', links: [{ label: 'نوبت‌دهی', href: '/nobat' }, { label: 'مراقبت پس از درمان', href: '/care' }] },
		{ title: 'خدمات', links: [{ label: 'ایمپلنت', href: '/implant' }, { label: 'ارتودنسی', href: '/ortho' }] }
	],
	social: [
		{ network: 'instagram', href: 'https://instagram.com/sample' },
		{ network: 'bale', href: 'https://ble.ir/sample' }
	]
};
const PHONE_ONLY = { groups: true, phone: '071 3200 0000' };

let admin: APIRequestContext;

async function save(group: string, patch: Record<string, unknown>, keep = true) {
	const current = await (await admin.get(`${ORIGIN}/v1/settings/${group}`)).json();
	const value = keep ? { ...current.value, ...patch } : patch;
	const res = await admin.post(`${ORIGIN}/v1/commands/settings.update`, {
		data: { group, value, version: current.version }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

async function open(browser: Browser, width: number, mode: 'light' | 'dark') {
	const context = await browser.newContext({
		viewport: { width, height: 800 },
		colorScheme: mode,
		reducedMotion: 'reduce',
		locale: 'fa-IR',
		timezoneId: 'Asia/Tehran'
	});
	const page = await context.newPage();
	const external: string[] = [];
	await page.route(
		(url) => url.origin !== ORIGIN,
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	await page.goto(ORIGIN);
	await page.evaluate(() => document.fonts.ready);
	return { page, context, external };
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	admin = await playwright.request.newContext();
	const login = await admin.post(`${ORIGIN}/v1/auth/login`, {
		data: { username: 'admin', password: 'e2e-password-123' }
	});
	expect(login.status()).toBe(204);
	await save('site', { name: NAME });
});

test.afterAll(async () => {
	await admin.dispose();
});

for (const [name, value] of [
	['full', FULL],
	['phone-only', PHONE_ONLY]
] as const)
	test(`the grouped footer, ${name}`, async ({ browser }) => {
		await save('footer', value, false);
		for (const width of [360, 1280])
			for (const mode of ['light', 'dark'] as const) {
				const { page, context, external } = await open(browser, width, mode);
				const footer = page.locator('.site-footer-groups');
				expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
				const axe = await new AxeBuilder({ page }).include('.site-footer').analyze();
				expect(axe.violations, `${width} ${mode}`).toEqual([]);
				// Every link is a tap target of at least 44 px each way.
				for (const link of await page.locator('.site-footer-groups a:not(.footer-credit a)').all()) {
					const box = (await link.boundingBox())!;
					expect(Math.min(box.width, box.height), await link.innerText()).toBeGreaterThanOrEqual(44);
				}
				// Every group is named by its visible title.
				if (name === 'full')
					for (const title of ['صفحه‌ها', 'بیماران', 'خدمات', 'شبکه‌های اجتماعی'])
						await expect(footer.getByRole('navigation', { name: title })).toBeVisible();
				await expect(footer).toHaveScreenshot(`${name}-${width}-${mode}.png`);
				expect(external).toEqual([]);
				await context.close();
			}
	});
