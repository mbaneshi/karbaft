import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';

/**
 * The approvals inbox (#685): one item of each source in its real shape (an
 * untrusted proposal with its input, a stale page change, a fresh page
 * change with its changes on the card, a message draft with its recipient
 * and exact text) at 360/1280 x light/dark, the empty state, both axe
 * clean, and one decision of each kind posted from the card.
 * The API is mocked here, with fixed dates.
 */
const ITEMS = [
	{
		source: 'proposal',
		id: 'p1',
		summary: 'ارسال پیامک تخفیف به همهٔ مشتریان (Eid sale)',
		created_at: '2026-12-06T09:00:00.000Z',
		expires_at: '2026-12-13T09:00:00.000Z',
		href: '/inbox',
		approve: { command: 'proposal.decide', input: { id: 'p1', approve: true } },
		reject: { command: 'proposal.decide', input: { id: 'p1', approve: false } },
		detail: {
			command: 'sms.send_all',
			origin: 'assistant',
			provenance: 'untrusted',
			input: { template: 'eid-sale', audience: 'all', note: 'تخفیف ۲۰ درصد' }
		}
	},
	{
		source: 'changeset',
		id: 'c1',
		summary: 'بخش خدمات را بالا ببر',
		created_at: '2026-12-07T09:00:00.000Z',
		expires_at: null,
		href: '/agent',
		approve: { command: 'changeset.approve', input: { id: 'c1' } },
		reject: { command: 'changeset.reject', input: { id: 'c1' } },
		detail: { stale: true, pages: ['home'] }
	},
	{
		source: 'changeset',
		id: 'c2',
		summary: 'عنوان صفحهٔ خانه را گرم‌تر کن',
		created_at: '2026-12-07T12:00:00.000Z',
		expires_at: null,
		href: '/agent',
		approve: { command: 'changeset.approve', input: { id: 'c2' } },
		reject: { command: 'changeset.reject', input: { id: 'c2' } },
		detail: { stale: false, pages: ['home'] }
	},
	{
		source: 'crm_outreach_draft',
		id: 'd1',
		summary: 'سلام، نمونهٔ کار ما را ببینید.',
		created_at: '2026-12-08T07:00:00.000Z',
		expires_at: null,
		href: '/crm/queue',
		approve: { command: 'crm.outreach.approve', input: { id: 'd1', version: 3 } },
		reject: { command: 'crm.outreach.reject', input: { id: 'd1', reason: '' } },
		detail: { channel: 'bale', asset_tag: 'intro-1', reason: 'فرصت تازه' }
	}
];

const home = (title: string) => ({
	slug: 'home',
	title: 'خانه',
	published: true,
	doc: { sections: [{ blocks: [{ id: 'hero', type: 'hero', props: { title } }] }] }
});
/** The fresh page change as its own screen reads it. */
const CHANGESET = {
	id: 'c2',
	status: 'proposed',
	summary: 'عنوان صفحهٔ خانه را گرم‌تر کن',
	ops: [{ command: 'page.change', input: { page_id: 'p1' } }],
	changes: [{ page_id: 'p1', slug: 'home', base_version: 4, before: home('به کافه نمونه خوش آمدید'), after: home('یک فنجان قهوه، مهمان ما') }],
	stale: false
};
/** What the CRM's own check says about the draft: the masked recipient and the exact text. */
const CHECK = { ok: true, recipient_masked: '@ali•••', channel: 'bale', version: 3, body: 'سلام، نمونهٔ کار ما را ببینید.\nلغو: ۱۱' };

type View = 'list' | 'empty';

async function mock(page: Page, view: View) {
	await page.route('**/v1/inbox', (route) =>
		route.fulfill({ json: { items: view === 'list' ? ITEMS : [], failed: [] } })
	);
	await page.route('**/v1/changesets/c2', (route) => route.fulfill({ json: CHANGESET }));
	await page.route('**/v1/commands/crm.outreach.check', (route) => route.fulfill({ json: CHECK }));
}

async function show(page: Page, view: View, mode: (typeof MODES)[number]) {
	await mock(page, view);
	await open(page, '/inbox', mode);
	if (view === 'list') {
		await page.getByText('بخش خدمات را بالا ببر').waitFor();
		await page.getByText('یک فنجان قهوه، مهمان ما').waitFor();
		await page.getByText('@ali•••').waitFor();
	}
	else await page.getByText('چیزی منتظر تصمیم شما نیست.').waitFor();
}

for (const view of ['list', 'empty'] as const) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`inbox ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`inbox-${view}-${size.width}-${mode}.png`, { fullPage: true });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: inbox ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

test('approving a proposal posts its own call', async ({ page, external }) => {
	void external;
	let body: unknown = null;
	await page.route('**/v1/commands/proposal.decide', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: {} });
	});
	await show(page, 'list', 'light');
	await page.getByRole('button', { name: 'تأیید: پیشنهاد دستیار' }).click();
	await expect.poll(() => body).toEqual({ id: 'p1', approve: true });
});

test('approving a message draft posts the version its check read', async ({ page, external }) => {
	void external;
	let body: unknown = null;
	await page.route('**/v1/commands/crm.outreach.approve', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { state: 'queued' } });
	});
	await show(page, 'list', 'light');
	await page.getByRole('button', { name: 'تأیید: پیام آمادهٔ ارسال' }).click();
	await expect.poll(() => body).toEqual({ id: 'd1', version: 3 });
});

test('approving a page change from its card posts to the changeset', async ({ page, external }) => {
	void external;
	let approved = false;
	await page.route('**/v1/changesets/c2/approve', (route) => {
		approved = true;
		return route.fulfill({ json: { ...CHANGESET, status: 'approved' } });
	});
	await show(page, 'list', 'light');
	await page.getByRole('button', { name: 'تأیید و انتشار' }).click();
	await expect.poll(() => approved).toBe(true);
});
