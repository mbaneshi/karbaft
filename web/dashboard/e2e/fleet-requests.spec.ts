import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import { mockMessage } from './operatorHomeMock';

/**
 * «ساخت دمو» on the control room (#194, #201): the request form and the
 * list of requests in every state, with the action each allows, at
 * 360/1280 × light/dark, axe clean; and the empty list. The API is mocked.
 */
const row = (id: string, site: string, state: string, extra: Record<string, unknown> = {}) => ({
	id,
	version: 2,
	updated_at: '2026-12-08T08:00:00.000Z',
	data: {
		site,
		pack: 'professional',
		business_name: `کلینیک ${site.replace('demo-', '')}`,
		city: 'شیراز',
		phone: '09121234567',
		consent: true,
		host_id: 'arvan-box',
		state,
		...extra
	}
});

const ROWS = [
	row('r1', 'demo-lab', 'requested', { purpose: 'sample' }),
	row('r2', 'demo-noor', 'provisioning', { job_step: 'provisioned' }),
	row('r3', 'demo-sina', 'ready', { link_sent: true, purpose: 'client' }),
	row('r4', 'demo-rose', 'link_failed'),
	row('r5', 'demo-park', 'failed', { failed_step: 'pack_applied' }),
	row('r6', 'demo-arya', 'suspended'),
	row('r7', 'demo-mehr', 'failed', { failed_step: 'host_old' })
];

type View = 'list' | 'empty';

async function mock(page: Page, view: View) {
	await page.route('**/v1/site/info', (route) =>
		route.fulfill({
			json: { site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true }
		})
	);
	await page.route('**/v1/fleet/status', (route) =>
		route.fulfill({
			json: {
				zone: 'karbaft.ir',
				stale_after_secs: 900,
				hosts: [{ host_id: 'arvan-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]
			}
		})
	);
	await page.route('**/v1/entities/fleet_site_request**', (route) =>
		route.fulfill({ json: { items: view === 'list' ? ROWS : [], next: null } })
	);
}

async function show(page: Page, view: View, mode: (typeof MODES)[number]) {
	await mock(page, view);
	await open(page, '/fleet/requests', mode);
	await page.getByTestId('request-form').waitFor();
	await page.getByTestId(view === 'list' ? 'requests' : 'empty').waitFor();
}

for (const view of ['list', 'empty'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`fleet requests ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`fleet-requests-${view}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: fleet requests ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

for (const mode of MODES) {
	test(`fleet requests from a message 360 ${mode}`, async ({ page, external }) => {
		void external;
		await page.setViewportSize(SIZES[0]);
		await mock(page, 'empty');
		await mockMessage(page);
		await open(page, '/fleet/requests?lead=L1', mode);
		const panel = page.getByTestId('from-lead');
		await expect(panel).toBeVisible();
		await panel.scrollIntoViewIfNeeded();
		await expect(page).toHaveScreenshot(`fleet-requests-message-360-${mode}.png`);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('each state offers only its own action', async ({ page, external }) => {
	void external;
	await show(page, 'list', 'light');
	await expect(page.getByRole('button', { name: 'تأیید' })).toHaveCount(1);
	await expect(page.getByRole('button', { name: 'توقف' })).toHaveCount(2);
	await expect(page.getByRole('button', { name: 'ادامه' })).toHaveCount(1);
	await expect(page.getByText('ساخت هنگام چیدن بسته متوقف شد.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'دوباره بفرست' })).toHaveCount(2);
});

test('accept runs fleet.site.accept', async ({ page, external }) => {
	void external;
	await show(page, 'list', 'light');
	const posted = page.waitForRequest((r) => r.method() === 'POST' && r.url().endsWith('/v1/commands/fleet.site.accept'));
	await page.getByRole('button', { name: 'تأیید' }).click();
	expect((await posted).postDataJSON()).toEqual({ id: 'r1' });
});

// The client's details and the look (RFC §10.9): a pack with looks, the
// section open and filled, at 360/1280 light, axe clean; and what is sent.
async function fillDetails(page: Page) {
	await mock(page, 'empty');
	await open(page, '/fleet/requests?pack=dental', 'light');
	await page.getByTestId('request-form').waitFor();
	await page.getByTestId('empty').waitFor();
	await page.getByLabel('نمونه برای نشان دادن').check();
	await page.getByTestId('site-details').locator('summary').click();
	await page.getByLabel('تلفن ثابت روی سایت').fill('021 0000 0000');
	await page.getByLabel('نشانی').fill('خیابان نمونه، پلاک ۱');
	await page.getByLabel('پیوند نقشه').fill('http://example.com/map');
	await page.getByLabel('ساعت کاری').fill('شنبه تا چهارشنبه ۹ تا ۱۷');
}

for (const size of SIZES) {
	test(`fleet requests details ${size.width} light`, async ({ page, external }) => {
		void external;
		await page.setViewportSize(size);
		await fillDetails(page);
		await expect(page.getByRole('group', { name: 'ظاهر', exact: true })).toBeVisible();
		// The map link is not https: said under the field, before anything is sent.
		await expect(page.getByText('پیوند نقشه با https:// شروع شود و فاصله نداشته باشد.')).toBeVisible();
		// The page as read from the top, with no field in focus.
		await page.evaluate(() => {
			(document.activeElement as HTMLElement | null)?.blur();
			window.scrollTo(0, 0);
		});
		await expect(page).toHaveScreenshot(`fleet-requests-details-${size.width}-light.png`, { fullPage: true });
	});
}

test('axe: fleet requests details', async ({ page, external }) => {
	void external;
	await fillDetails(page);
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});
