import AxeBuilder from '@axe-core/playwright';
import type { WalletStatus } from '../src/lib/types';
import { walletReads } from './walletMock';
import type { Locator, Page } from '@playwright/test';
import { expect, MODES, open, quiet, SIZES, test } from './fixtures';

/**
 * Content screens and the rest on the kit (W1-C2, #108): entity lists and
 * editor, the assistant, Daftar's front page, failed messages, usage,
 * wallet, account and sign-in — screenshotted at 360/1280 × light/dark and
 * axe clean; keyboard walks for list → editor → save and the assistant's
 * send flow. The API is mocked here, on top of `fixtures.ts`.
 */
const text = (label: string, extra: Record<string, unknown> = {}) => ({ type: 'string', 'x-label': label, 'x-widget': 'text', ...extra });

const POST_SCHEMA = {
	type: 'object',
	'x-order': ['title', 'slug', 'body', 'published', 'published_at'],
	properties: {
		slug: text('نشانی'),
		title: text('عنوان', { minLength: 1, maxLength: 200 }),
		body: { type: 'string', 'x-label': 'متن', 'x-widget': 'markdown' },
		published: { type: 'boolean', 'x-label': 'منتشر شود' },
		published_at: { type: ['string', 'null'], 'x-label': 'زمان انتشار', 'x-widget': 'datetime', 'x-timezone': 'Asia/Tehran' }
	},
	required: ['slug', 'title', 'body', 'published']
};
/** The style keys of a section and a page block, each a choice of steps (the kernel's `node::style_schema`). */
const STEPS = ['0', '2xs', 'xs', 's', 'm', 'l', 'xl', '2xl', '3xl'];
const STEP_LABELS = ['صفر', 'بسیار بسیار کم', 'بسیار کم', 'کم', 'معمولی', 'زیاد', 'بسیار زیاد', 'بسیار بسیار زیاد', 'بیشترین'];
const SCREEN_STEPS = ['small', 'tablet', 'desktop'];
const SCREEN_LABELS = ['گوشی کوچک', 'تبلت', 'رایانه'];
const choice = (label: string, values: string[], labels: string[]) => ({
	type: ['string', 'null'],
	enum: [...values, null],
	'x-label': label,
	'x-labels': [...labels, 'پیش‌فرض']
});
const X_STYLE = {
	section: {
		type: 'object',
		'x-order': ['surface', 'space_block', 'gap', 'width', 'hide_below', 'hide_from'],
		properties: {
			surface: choice('رنگ زمینه', ['light', 'muted', 'brand', 'inverse'], ['روشن', 'ملایم', 'رنگ برند', 'معکوس']),
			space_block: choice('فاصلهٔ بالا و پایین', ['tight', 'normal', 'loose'], ['کم', 'معمولی', 'زیاد']),
			gap: choice('فاصلهٔ میان بلوک‌ها', STEPS, STEP_LABELS),
			width: choice('پهنای محتوا', ['narrow'], ['باریک، برای خواندن']),
			hide_below: choice('پنهان در صفحه‌های کوچک‌تر از', SCREEN_STEPS, SCREEN_LABELS),
			hide_from: choice('پنهان از این اندازه به بالا', SCREEN_STEPS, SCREEN_LABELS)
		}
	},
	block: {
		type: 'object',
		'x-order': ['space_after', 'hide_below', 'hide_from'],
		properties: {
			space_after: choice('فاصلهٔ پس از بلوک', STEPS, STEP_LABELS),
			hide_below: choice('پنهان در صفحه‌های کوچک‌تر از', SCREEN_STEPS, SCREEN_LABELS),
			hide_from: choice('پنهان از این اندازه به بالا', SCREEN_STEPS, SCREEN_LABELS)
		}
	}
};
const PAGE_SCHEMA = {
	type: 'object',
	'x-order': ['title', 'slug', 'doc', 'published'],
	properties: {
		slug: text('نشانی'),
		title: text('عنوان', { minLength: 1, maxLength: 200 }),
		doc: {
			type: 'object',
			'x-label': 'محتوا',
			'x-widget': 'blocks',
			'x-style': X_STYLE,
			'x-block-groups': [
				{ id: 'intro', label: 'معرفی' },
				{ id: 'content', label: 'محتوا' },
				{ id: 'chrome', label: 'سربرگ و پانویس' }
			],
			'x-blocks': [
				{
					type: 'hero',
					label: 'بنر بالای صفحه',
					hint: 'عنوان بزرگ و دکمهٔ اصلی، در آغاز صفحه.',
					icon: 'megaphone',
					group: 'intro',
					variants: [
						{ id: 'centered', label: 'وسط‌چین', hint: 'عنوان و دکمه وسط، روی کادر.', description: '' },
						{ id: 'plain', label: 'ساده', hint: 'متن ساده از راست، بدون کادر.', description: '' }
					],
					schema: {
						type: 'object',
						'x-order': ['title', 'subtitle', 'cta_label', 'cta_href'],
						properties: {
							title: { type: 'string', 'x-label': 'عنوان' },
							subtitle: { type: ['string', 'null'], 'x-label': 'زیرعنوان' },
							cta_label: { type: ['string', 'null'], 'x-label': 'متن دکمه' },
							cta_href: { type: ['string', 'null'], 'x-label': 'پیوند دکمه', 'x-widget': 'link' }
						}
					}
				},
				{
					type: 'cards',
					label: 'کارت‌ها',
					hint: 'چند کارت کوتاه، مثل ویژگی‌ها یا مراحل کار.',
					icon: 'squares',
					group: 'content',
					variants: [{ id: 'grid', label: 'شبکه', hint: 'کارت‌ها کنار هم در چند ستون.', description: '' }],
					schema: {
						type: 'object',
						$defs: {
							CardItem: {
								type: 'object',
								'x-order': ['title', 'body'],
								properties: {
									title: { type: 'string', 'x-label': 'عنوان' },
									body: { type: ['string', 'null'], 'x-label': 'توضیح', 'x-widget': 'textarea' }
								}
							}
						},
						properties: {
							title: { type: ['string', 'null'], 'x-label': 'عنوان' },
							items: { type: 'array', 'x-label': 'کارت‌ها', items: { $ref: '#/$defs/CardItem' } }
						}
					}
				},
				{ type: 'header', label: 'سربرگ سایت', icon: 'menu', group: 'chrome', schema: { type: 'object', properties: {} } }
			]
		},
		published: { type: 'boolean', 'x-label': 'منتشر شود' }
	}
};
const ABOUT = {
	slug: 'about',
	title: 'دربارهٔ ما',
	published: true,
	doc: {
		sections: [
			{ band: 'muted', blocks: [{ id: 'b-hero', type: 'hero', props: { title: 'دفتر حسابداری کوچک در شیراز', cta_label: 'تماس با ما', cta_href: '/new-office' } }] },
			{
				blocks: [
					{
						id: 'b-cards',
						type: 'cards',
						props: { title: 'چرا ما', items: [{ title: 'دقیق', body: 'دفترها را هر ماه می‌بندیم.\nگزارش ساده می‌فرستیم.' }] }
					}
				]
			}
		]
	}
};
/** As the FAQ module sends it (notes 48–50): keys sorted, `x-order`, the answer multi-line, the order field hidden. */
const FAQ_SCHEMA = {
	type: 'object',
	'x-order': ['question', 'answer', 'published'],
	properties: {
		answer: text('پاسخ', { 'x-widget': 'textarea' }),
		position: { type: 'integer', 'x-label': 'ترتیب', 'x-hidden': true },
		published: { type: 'boolean', 'x-label': 'منتشر شود' },
		question: text('پرسش', { minLength: 1, maxLength: 300 })
	},
	required: ['question', 'answer', 'position', 'published']
};

const MODULES = [
	{
		id: 'site',
		version: '1',
		label: 'سایت',
		enabled: true,
		reason: null,
		settings: [],
		entities: [
			{ type: 'page', label: 'صفحه', label_plural: 'صفحه‌ها', title_field: 'title', schema: PAGE_SCHEMA },
			{ type: 'post', label: 'نوشته', label_plural: 'وبلاگ', title_field: 'title', schema: POST_SCHEMA }
		]
	},
	{
		id: 'faq',
		version: '1',
		label: 'پرسش‌های متداول',
		enabled: true,
		reason: null,
		settings: [],
		entities: [{ type: 'faq_item', label: 'پرسش', label_plural: 'پرسش‌های متداول', title_field: 'question', schema: FAQ_SCHEMA }]
	}
];

const post = (id: string, title: string, published: boolean, updated: string) => ({
	id,
	version: 3,
	data: { slug: id, title, body: 'متن نمونه', published, published_at: '2026-12-07T12:22:55.569Z' },
	updated_at: updated
});
const POSTS = [
	post('tax-1405', 'راهنمای مالیات ۱۴۰۵', true, '2026-12-07T08:30:00Z'),
	post('new-office', 'دفتر تازهٔ ما در شیراز', false, '2026-12-05T12:10:00Z'),
	post('faq-ledger', 'دفتر حساب ساده برای کسب‌وکار کوچک', true, '2026-11-28T16:45:00Z')
];

const CHANGESET = {
	id: 'cs1',
	status: 'proposed',
	summary: 'صفحهٔ «دربارهٔ ما» با یک بخش معرفی',
	stale: false,
	ops: [{ command: 'page.create', input: {} }],
	changes: [
		{
			page_id: 'new-0',
			slug: 'about',
			base_version: 0,
			before: null,
			after: {
				slug: 'about',
				title: 'دربارهٔ ما',
				published: true,
				doc: { sections: [{ blocks: [{ id: 'intro', type: 'text', props: { body: 'ما یک دفتر حسابداری کوچک در شیرازیم.' } }] }] }
			}
		}
	]
};

const col = (name: string, kind = 'text') => ({
	name,
	label: null,
	sql_type: 'TEXT',
	kind,
	nullable: true,
	primary_key: false,
	mask: 'visible',
	sortable: true,
	foreign_key: null
});
const table = (name: string, cls: string, rows: number, label: string | null = null, editable = false, text?: string) => ({
	name,
	label,
	class: cls,
	entity_type: label ? name : null,
	// An entity's `x-description`, as the server sends it.
	...(text ? { text } : {}),
	editable,
	owner_screen: null,
	rows,
	columns: [col('id')]
});

const WALLET: WalletStatus = {
	mode: 'prepaid',
	balance_rial: 1_970_000,
	held_rial: 50_000,
	available_rial: 1_920_000,
	holds: [{ id: 3, at: '2026-12-08T05:00:00Z', amount_rial: 50_000, capability: 'ai', expires_at: '2026-12-08T05:15:00Z' }],
	totals: [
		{ capability: 'ai', spent_rial: 30_000, quantity: 12_000, uses: 14 },
		{ capability: 'sms', spent_rial: 8_400, quantity: 12, uses: 12 }
	],
	prices: {
		ai_hold_rial: 50_000,
		min_charge_rial: 700,
		ai_markup_percent: 20,
		ai_models: [{ model: 'gpt-4o-mini', prompt_per_1k_rial: 300, completion_per_1k_rial: 1_200 }],
		units: [{ capability: 'sms', unit: 'message', rial_per_unit: 700 }]
	},
	prices_source: 'operator'
};
const ledger = (id: number, kind: string, amount: number, capability: string | null, at: string) => ({
	id,
	at,
	kind,
	amount_rial: amount,
	capability,
	provider: null,
	unit: null,
	quantity: null,
	ref: null,
	hold_id: null,
	actor: 'system',
	note: null
});

const API: Record<string, unknown> = {
	'GET /v1/modules': MODULES,
	'GET /v1/entities/post': { items: POSTS, next: null },
	'GET /v1/entities/page': { items: POSTS.slice(0, 2), next: null },
	'GET /v1/entities/faq_item': { items: [], next: null },
	'GET /v1/entities/post/tax-1405': { id: 'tax-1405', version: 3, data: POSTS[0].data },
	'GET /v1/entities/post/tax-1405/revisions': {
		items: [
			{ at: '2026-12-07T08:30:00Z', actor: 'u-1', actor_kind: 'human', actor_name: 'admin', event: 'updated', version: 3, data: POSTS[0].data },
			{ at: '2026-12-06T10:00:00Z', actor: 'agent:u-1', actor_kind: 'agent', actor_name: 'admin', event: 'updated', version: 2, data: { ...POSTS[0].data, title: 'مالیات ۱۴۰۵' } },
			{ at: '2026-12-05T09:00:00Z', actor: 'system', actor_kind: 'system', actor_name: null, event: 'created', version: 1, data: { ...POSTS[0].data, title: 'پیش‌نویس' } }
		]
	},
	'PUT /v1/entities/post/tax-1405': { version: 4 },
	'GET /v1/entities/page/about': { id: 'about', version: 2, data: ABOUT },
	'GET /v1/entities/page/about/revisions': {
		items: [{ at: '2026-12-06T10:00:00Z', actor: 'system', actor_kind: 'system', actor_name: null, event: 'created', version: 1, data: ABOUT }]
	},
	'GET /v1/changesets': [],
	'GET /v1/changesets/cs1': CHANGESET,
	'POST /v1/agent/chat': { conversation_id: 'c1', reply: 'پیش‌نویس صفحه را ساختم. پیش از انتشار آن را ببینید.', changeset_id: 'cs1' },
	'GET /v1/agent/conversations/c1': {
		messages: [
			{ role: 'user', content: 'یک صفحهٔ «دربارهٔ ما» بساز.' },
			{ role: 'assistant', content: 'پیش‌نویس صفحه را ساختم. پیش از انتشار آن را ببینید.' }
		]
	},
	'GET /v1/daftar/tables': {
		tables: [
			table('site_post', 'entity', 3, 'وبلاگ', true),
			table('faq_item', 'entity', 0, 'پرسش‌های متداول', true, 'پرسش‌های متداول و پاسخ‌هایشان.'),
			table('users', 'personal', 2),
			table('_sqlx_migrations', 'infrastructure', 15),
			table('event_log', 'infrastructure', 1240),
			table('settings', 'infrastructure', 6)
		]
	},
	'GET /v1/storage/files': {
		items: [
			storedFile('f1', 'Screenshot 2026-12-09 at 16.04.16.png', 'image/png', 831_488, '2026-12-09T19:00:00Z'),
			storedFile('f2', 'فاکتور آذر.pdf', 'application/pdf', 1_536, '2026-12-08T08:00:00Z'),
			storedFile('f3', 'logo.png', 'image/png', 12_288, '2026-12-07T08:00:00Z', { kind: 'media' }),
			storedFile('f4', 'قرارداد.docx', 'application/vnd.openxmlformats-officedocument.wordprocessingml.document', 48_000, '2026-12-06T08:00:00Z', { subject_id: 'u-7f3a' })
		],
		next: null
	},
	'GET /v1/storage/quota': {
		subject_id: 'site',
		max_bytes: 1024 ** 3,
		used_bytes: 893_312,
		reserved_bytes: 0,
		available_bytes: 1024 ** 3 - 893_312,
		max_file_bytes: 5 * 1024 ** 3,
		max_small_bytes: 10 * 1024 ** 2,
		backend: 'local'
	},
	'GET /v1/outbox/failures': {
		total: 2,
		items: [
			{
				id: 'o1',
				channel: 'bale',
				recipient: '…777',
				created_at: '2026-12-07T09:00:00Z',
				failed_at: '2026-12-07T09:20:00Z',
				attempts: 5,
				error: 'bale: 403 bot_blocked',
				retryable: true
			},
			{
				id: 'o2',
				channel: 'bale',
				recipient: '…120',
				created_at: '2026-11-20T09:00:00Z',
				failed_at: '2026-11-20T09:40:00Z',
				attempts: 5,
				error: null,
				retryable: false
			}
		]
	},
	'GET /v1/bot/links': {
		links: [{ id: 1, external_ref: 'ext:1', created_at: '2026-12-08T05:00:00Z', expires_at: '2027-01-07T05:00:00Z', last_used_at: null }]
	},
	'POST /v1/bot/link-codes': { code: 'demo-123456', expires_at: '2026-12-08T05:10:00Z' },
	'GET /v1/ai/invocations': {
		items: [
			{ id: 3, at: '2026-12-08T05:10:00Z', turn_ref: 't3', call_index: 0, conversation_id: 'c1', actor_sub: 'u1', agent_sub: 'a1', provider: 'example', cached_tokens: 0, reasoning_tokens: 0, list_price_rial: 900, currency: 'IRR', latency_ms: 120, tool_call_names: [], model: 'gpt-4o-mini', prompt_tokens: 1200, completion_tokens: 340, estimated_cost_rial: 750, customer_charge_rial: 900, status: 'ok', error_category: null },
			{ id: 2, at: '2026-12-08T05:05:00Z', turn_ref: 't2', call_index: 0, conversation_id: 'c1', actor_sub: 'u1', agent_sub: 'a1', provider: 'example', cached_tokens: 0, reasoning_tokens: 0, list_price_rial: 900, currency: 'IRR', latency_ms: 120, tool_call_names: [], model: 'gpt-4o-mini', prompt_tokens: null, completion_tokens: null, estimated_cost_rial: null, customer_charge_rial: 0, status: 'error', error_category: 'quota' },
			{ id: 1, at: '2026-12-08T05:00:00Z', turn_ref: 't1', call_index: 0, conversation_id: 'c1', actor_sub: 'u1', agent_sub: 'a1', provider: 'example', cached_tokens: 0, reasoning_tokens: 0, list_price_rial: 900, currency: 'IRR', latency_ms: 120, tool_call_names: [], model: 'gpt-4o-mini', prompt_tokens: null, completion_tokens: null, estimated_cost_rial: 0, customer_charge_rial: 0, status: 'ok', error_category: null }
		]
	},
	'GET /v1/reads/kernel.wallet': walletReads(WALLET).wallet,
	'GET /v1/reads/kernel.wallet_features': walletReads(WALLET).features,
	'GET /v1/reads/kernel.wallet_ledger': {
		entries: [
			ledger(3, 'capture', 3_000, 'ai', '2026-12-08T05:10:00Z'),
			ledger(2, 'hold', 50_000, 'ai', '2026-12-08T05:00:00Z'),
			ledger(1, 'topup', 2_000_000, null, '2026-12-01T07:00:00Z')
		],
		page: { next: null }
	}
};

function storedFile(id: string, filename: string, content_type: string, size_bytes: number, created_at: string, extra: Record<string, unknown> = {}) {
	return { id, subject_id: 'site', kind: 'file', filename, content_type, size_bytes, state: 'ready', created_at, expires_at: null, ...extra };
}

/** A tiny PNG every image preview answers with (the grid scales it to the tile). */
const PREVIEW_PNG = Buffer.from(
	'iVBORw0KGgoAAAANSUhEUgAAAAgAAAAGCAIAAABxZ0isAAAAYUlEQVR4nA3JMQFEMQhEwVPyRSAiDQ7WAc2rqdPgYEWg8jLt/D4c+GBh8MXGi38fE8xhxMBcxswyLzroQ4uGvrTppV9UUIcSBXUpU0u9UKCDhEAXGS16kUEeUiTkJU0u+QdIeDx5L7MdLQAAAABJRU5ErkJggg==',
	'base64'
);

async function mock(page: Page, over: Record<string, unknown> = {}) {
	const api = { ...API, ...over };
	await page.route('**/v1/**', (route) => {
		const req = route.request();
		const key = `${req.method()} ${new URL(req.url()).pathname}`;
		if (/^GET \/v1\/storage\/files\/[^/]+\/preview$/.test(key)) return route.fulfill({ body: PREVIEW_PNG, contentType: 'image/png' });
		// The page editor's live preview: a fixed, simple page, so the baseline shows the column.
		if (key === 'POST /v1/theme/preview') return route.fulfill({ json: { html: '<!doctype html><html lang="fa" dir="rtl"><body style="font-family:sans-serif;margin:1.5rem"><h1>درباره ما</h1><p>این صفحه همان‌طور که دیده می‌شود.</p></body></html>', pages: [], colors: null } });
		if (key in api) return route.fulfill({ json: api[key] });
		return route.fallback();
	});
}

/** See `unstuck.css`. */
const UNSTUCK = 'e2e/unstuck.css';

/** Wait until tables and sections have settled. */
async function settle(page: Page) {
	await quiet(page);
	await page.waitForFunction(() => !document.querySelector('[aria-busy="true"]'));
	await page.evaluate(() => document.fonts.ready);
	// A live page preview draws in a frame a moment after the page: wait for its content.
	// The editor of a page, wide enough for the preview column, always has one.
	if (page.url().includes('/e/page/') && (page.viewportSize()?.width ?? 0) >= 1024) {
		await page.locator('iframe[data-preview-mode]').waitFor();
		await page.frameLocator('iframe[data-preview-mode]').getByRole('heading', { name: 'درباره ما' }).waitFor();
	}
}

const SCREENS: { name: string; path: string; setup?: (page: Page) => Promise<void> }[] = [
	{ name: 'faq-empty', path: '/e/faq_item' },
	{ name: 'faq-new', path: '/e/faq_item/new' },
	{ name: 'posts', path: '/e/post' },
	{ name: 'post-editor', path: '/e/post/tax-1405' },
	{ name: 'page-editor', path: '/e/page/about' },
	{ name: 'agent-empty', path: '/agent' },
	{
		name: 'agent-conversation',
		path: '/agent',
		setup: async (page) => {
			await page.addInitScript(() => sessionStorage.setItem('agent.conversation', 'c1'));
			await mock(page, { 'GET /v1/changesets': [CHANGESET] });
		}
	},
	{ name: 'daftar', path: '/daftar' },
	{ name: 'files', path: '/files' },
	{ name: 'outbox', path: '/outbox' },
	{ name: 'usage', path: '/usage' },
	{ name: 'wallet', path: '/wallet' },
	{ name: 'account', path: '/account' }
];

for (const s of SCREENS) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`${s.name} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await mock(page);
				await s.setup?.(page);
				await page.setViewportSize(size);
				await open(page, s.path, mode);
				await settle(page);
				await expect(page).toHaveScreenshot(`${s.name}-${size.width}-${mode}.png`, { fullPage: true, stylePath: UNSTUCK });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: ${s.name} ${mode}`, async ({ page, external }) => {
			void external;
			await mock(page);
			await s.setup?.(page);
			await open(page, s.path, mode);
			await settle(page);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

/** Sign-in has no frame (no `#main` from the shell until the screen renders its own). */
async function openLogin(page: Page, mode: 'light' | 'dark') {
	await page.addInitScript((m) => localStorage.setItem('karb.dashboard.mode', m), mode);
	await page.goto('/admin/login');
	await page.waitForSelector('#phone');
	await page.evaluate(() => document.fonts.ready);
}

for (const size of SIZES) {
	for (const mode of MODES) {
		test(`login ${size.width} ${mode}`, async ({ page, external }) => {
			void external;
			await page.setViewportSize(size);
			await openLogin(page, mode);
			await expect(page).toHaveScreenshot(`login-${size.width}-${mode}.png`, { fullPage: true });
		});
	}
}
for (const mode of MODES) {
	test(`axe: login ${mode}`, async ({ page, external }) => {
		void external;
		await openLogin(page, mode);
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	});
}

test('keyboard: entity list → editor → save', async ({ page, external }) => {
	void external;
	await mock(page);
	let saved: unknown = null;
	await page.route('**/v1/entities/post/tax-1405', (route) => {
		if (route.request().method() === 'PUT') {
			saved = route.request().postDataJSON();
			return route.fulfill({ json: { version: 4 } });
		}
		return route.fallback();
	});
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/e/post', 'light');
	await settle(page);
	const search = page.getByRole('searchbox', { name: 'جست‌وجو' });
	await search.focus();
	// Search field → the grid (one tab stop, on the header) → down to the first row → Enter opens its editor.
	await page.keyboard.press('Tab');
	await expect(page.getByRole('columnheader', { name: 'عنوان' })).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await expect(page.getByRole('gridcell').first()).toBeFocused();
	await expect(page.getByRole('gridcell').first()).toHaveText('راهنمای مالیات ۱۴۰۵');
	await page.keyboard.press('Enter');
	// On a wide screen the row opens in a side panel; its link goes to the full editor.
	await page.getByRole('dialog').getByRole('link', { name: 'باز کردن کامل' }).click();
	await expect(page).toHaveURL(/\/admin\/e\/post\/tax-1405$/);
	const title = page.getByLabel('عنوان', { exact: false }).first();
	await expect(title).toHaveValue('راهنمای مالیات ۱۴۰۵');
	await title.focus();
	await page.keyboard.press('End');
	await page.keyboard.type(' (به‌روز)');
	await page.keyboard.press('Enter');
	await expect.poll(() => saved).not.toBeNull();
	expect(saved).toMatchObject({ version: 3, data: { title: 'راهنمای مالیات ۱۴۰۵ (به‌روز)' } });
	await expect(page.getByText('ذخیره شد.')).toBeVisible();
});

test('an empty list says what goes here and offers one button for the first one (#177)', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/e/faq_item', 'light');
	await settle(page);
	const header = page.locator('.page-header');
	await expect(header).toContainText('پرسش‌هایی که مشتری زیاد می‌پرسد.');
	// the guide below the header does not repeat that line (the menu's own copy is for screen readers)
	await expect(page.locator('#main').getByText('پرسش‌هایی که مشتری زیاد می‌پرسد.')).toHaveCount(1);
	await expect(page.getByText('نمونه: «ایمپلنت درد دارد؟» و پاسخ کوتاه آن.', { exact: false }).last()).toBeVisible();
	await expect(page.getByRole('button', { name: /^اولین .+ را اضافه کنید$/ })).toBeVisible();
});

test('Esc on the entity editor: a popover first, then cancel, asking when the form changed (#176)', async ({ page, external }) => {
	void external;
	await mock(page);
	await page.setViewportSize({ width: 1280, height: 860 });
	await open(page, '/e/post/tax-1405', 'light');
	await settle(page);
	const title = page.getByLabel('عنوان', { exact: false }).first();
	await expect(title).toHaveValue('راهنمای مالیات ۱۴۰۵');

	// Esc in the open date picker closes only the picker.
	await page.getByRole('button', { name: 'زمان انتشار' }).click();
	await expect(page.getByRole('grid')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('grid')).toBeHidden();
	// Esc in the open hour list closes only the list.
	await page.getByRole('combobox', { name: 'ساعت' }).click();
	await expect(page.getByRole('listbox')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('listbox')).toBeHidden();
	await expect(page).toHaveURL(/\/admin\/e\/post\/tax-1405$/);

	// Changed: Esc asks; «ادامهٔ ویرایش» (and Esc in the question) keeps the text.
	await title.focus();
	await page.keyboard.press('End');
	await page.keyboard.type(' (پیش‌نویس)');
	await page.keyboard.press('Escape');
	const ask = page.getByRole('dialog', { name: 'تغییرات ذخیره نشده‌اند' });
	await expect(ask).toBeVisible();
	await ask.getByRole('button', { name: 'ادامهٔ ویرایش' }).click();
	await expect(ask).toBeHidden();
	await expect(title).toHaveValue('راهنمای مالیات ۱۴۰۵ (پیش‌نویس)');
	await title.focus();
	await page.keyboard.press('Escape');
	await expect(ask).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(ask).toBeHidden();
	await expect(page).toHaveURL(/\/admin\/e\/post\/tax-1405$/);
	await title.focus();
	await page.keyboard.press('Escape');
	await ask.getByRole('button', { name: 'بستن بدون ذخیره' }).click();
	await expect(page).toHaveURL(/\/admin\/e\/post$/);
});

test('Esc on an unchanged new entity form goes straight back to the list (#176)', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/e/post/new', 'light');
	await settle(page);
	await page.getByLabel('عنوان', { exact: false }).first().focus();
	await page.keyboard.press('Escape');
	await expect(page).toHaveURL(/\/admin\/e\/post$/);
});

/** The time selects of a `datetime` field look like every other kit select (#176). */
for (const mode of MODES) {
	test(`datetime selects: hover, open and waiting for a day, ${mode}`, async ({ page, external }) => {
		void external;
		await mock(page);
		await page.setViewportSize({ width: 1280, height: 860 });
		await open(page, '/e/post/tax-1405', mode);
		await settle(page);
		const field = page.locator('.datetime');
		const hour = page.getByRole('combobox', { name: 'ساعت' });
		await hour.hover();
		await expect(field).toHaveScreenshot(`datetime-hover-1280-${mode}.png`, { stylePath: UNSTUCK });
		await hour.click();
		await expect(page.getByRole('listbox')).toBeVisible();
		await expect(page).toHaveScreenshot(`datetime-open-1280-${mode}.png`, { stylePath: UNSTUCK });
		await page.keyboard.press('Escape');

		await open(page, '/e/post/new', mode);
		await settle(page);
		await expect(page.getByRole('combobox', { name: 'ساعت' })).toBeDisabled();
		await expect(page.getByText('به وقت ایران. اول روز را انتخاب کنید، بعد ساعت را.')).toBeVisible();
		await expect(page.locator('.datetime')).toHaveScreenshot(`datetime-empty-1280-${mode}.png`, { stylePath: UNSTUCK });
	});
}

test('the last-changed column sorts on the server', async ({ page, external }) => {
	void external;
	await mock(page);
	const sorts: string[] = [];
	await page.route('**/v1/entities/post?*', (route) => {
		sorts.push(new URL(route.request().url()).search);
		return route.fulfill({ json: API['GET /v1/entities/post'] });
	});
	await open(page, '/e/post', 'light');
	await settle(page);
	await page.getByRole('button', { name: /آخرین تغییر/ }).click();
	await expect.poll(() => sorts.some((s) => s.includes('sort=updated_at'))).toBe(true);
});

test('keyboard: the assistant send flow', async ({ page, external }) => {
	void external;
	await mock(page);
	let asked = '';
	await page.route('**/v1/agent/chat', (route) => {
		asked = route.request().postDataJSON().text;
		return route.fulfill({ json: API['POST /v1/agent/chat'] });
	});
	await open(page, '/agent', 'light');
	await expect(page.getByRole('heading', { level: 1, name: 'دستیار' })).toBeVisible();
	// An example request fills the box and moves focus there.
	await page.getByRole('button', { name: /صفحهٔ «دربارهٔ ما»/ }).focus();
	await page.keyboard.press('Enter');
	const box = page.getByRole('textbox', { name: 'پیام شما' });
	await expect(box).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => asked).toContain('دربارهٔ ما');
	await expect(page.getByText('پیش‌نویس صفحه را ساختم.', { exact: false })).toBeVisible();
	// The proposal stands inside the reply that made it, not in a list above.
	const reply = page.getByRole('listitem').filter({ hasText: 'پیش‌نویس صفحه را ساختم.' }).first();
	await expect(reply.getByRole('button', { name: 'تأیید و انتشار' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'پیشنهادهای در انتظار' })).toHaveCount(0);
});

test('Daftar shows _sqlx_migrations under technical details, underscore first, with its Persian title', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/daftar', 'light');
	await page.getByText('جزئیات فنی', { exact: true }).click();
	const card = page.getByRole('link', { name: 'نسخه‌های پایگاه داده' });
	await expect(card).toBeVisible();
	const label = page.locator('[data-table="_sqlx_migrations"] bdi[dir="ltr"]');
	await expect(label).toHaveText('_sqlx_migrations');
	// Rendered left-to-right: the underscore is the leftmost glyph.
	const [first, last] = await label.evaluate((el) => {
		const r = document.createRange();
		const t = el.firstChild!;
		r.setStart(t, 0);
		r.setEnd(t, 1);
		const a = r.getBoundingClientRect().left;
		r.setStart(t, t.textContent!.length - 1);
		r.setEnd(t, t.textContent!.length);
		return [a, r.getBoundingClientRect().left];
	});
	expect(first).toBeLessThan(last);
	await expect(card).toHaveCSS('text-decoration-line', 'none');
});


test('page editor on a site without the assistant: opens on the form, the chat says why', async ({ page, external }) => {
	void external;
	await mock(page, {
		'GET /v1/site/info': { site_name: 'کافه نمونه', currency: 'IRR', operator_name: 'ارائه‌دهندهٔ سرویس', bale_bot: true, assistant: false }
	});
	// Tall enough for the whole page: a full-page picture changes the window for a
	// moment, the layout switches, and the preview is drawn again under the picture.
	await page.setViewportSize({ width: 1280, height: 1460 });
	await open(page, '/e/page/about', 'light');
	await settle(page);
	const ways = page.getByRole('group', { name: 'شیوهٔ ویرایش' });
	await expect(ways.getByRole('button', { name: 'فرم' })).toHaveAttribute('aria-pressed', 'true');
	await ways.getByRole('button', { name: 'گفت‌وگو' }).click();
	await expect(page.getByText('دستیار در این سایت راه‌اندازی نشده است.', { exact: false })).toBeVisible();
	await expect(page.getByRole('textbox', { name: 'پیام شما' })).toHaveCount(0);
	// The preview draws after the form: the picture waits for it.
	await expect(page.frameLocator('iframe').getByRole('heading', { name: 'درباره ما' })).toBeVisible();
	await expect(page).toHaveScreenshot('page-editor-no-assistant-1280-light.png');
});

for (const size of SIZES) {
	for (const [name, path] of [['post', '/e/post/tax-1405'], ['page', '/e/page/about']] as const) {
		test(`${name} editor ${size.width}: save stays in reach and covers no field`, async ({ page, external }) => {
			void external;
			await mock(page);
			await page.setViewportSize(size);
			await open(page, path, 'light');
			await settle(page);
			if (name === 'page') await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
			const save = page.getByRole('button', { name: 'ذخیره', exact: true });
			await expect(save).toBeDisabled();

			// Scrolled to the top of a long record, save is on screen and nothing lies over it.
			await page.evaluate(() => window.scrollTo(0, 0));
			const top = (await save.boundingBox())!;
			expect(top.y).toBeGreaterThanOrEqual(0);
			expect(top.y + top.height).toBeLessThanOrEqual(size.height);
			const uncovered = await save.evaluate((b) => {
				const r = b.getBoundingClientRect();
				return b.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
			});
			expect(uncovered).toBe(true);
			expect(top.height).toBeGreaterThanOrEqual(44);
			// The one picture of the row as it sticks, on the first screen of a record.
			if (name === 'post') await expect(page).toHaveScreenshot(`post-editor-stuck-${size.width}-light.png`);

			// At the end of the form the bar sits below the last field.
			const gap = await save.evaluate((b) => {
				const bar = b.closest('.actions') as HTMLElement;
				// The form's end, not the bar: a stuck bar is already "in view".
				bar.closest('form')!.scrollIntoView({ block: 'end' });
				const fields = [...bar.closest('form')!.querySelectorAll('input, textarea, select, button')].filter(
					(e) => !bar.contains(e) && e.getBoundingClientRect().height > 0
				);
				const lowest = Math.max(...fields.map((e) => e.getBoundingClientRect().bottom));
				return bar.getBoundingClientRect().top - lowest;
			});
			expect(gap).toBeGreaterThanOrEqual(0);

			// The last field, lying under the bar, is brought above it when the
			// keyboard reaches it (Tab, or the jump to an error: both are focus()).
			// The wide form is short: only in a window 700 px high does its last field
			// still get under the bar.
			if (size.width === 1280) await page.setViewportSize({ width: size.width, height: 700 });
			const clear = await save.evaluate((b) => {
				const bar = b.closest('.actions') as HTMLElement;
				const controls = [...bar.closest('form')!.querySelectorAll<HTMLElement>('input, textarea, select, button')].filter(
					(e) => !bar.contains(e) && e.getBoundingClientRect().height > 0 && !(e as HTMLInputElement).disabled && e.tabIndex >= 0
				);
				const last = controls[controls.length - 1];
				(document.activeElement as HTMLElement | null)?.blur();
				// Put the field where the bar is: its lower edge at the bottom of the window.
				window.scrollBy(0, last.getBoundingClientRect().bottom - window.innerHeight + 4);
				const hidden = last.getBoundingClientRect().bottom > bar.getBoundingClientRect().top;
				last.focus();
				return { hidden, gap: bar.getBoundingClientRect().top - last.getBoundingClientRect().bottom };
			});
			expect(clear.hidden, 'the test did not put the field under the bar').toBe(true);
			expect(clear.gap).toBeGreaterThanOrEqual(0);
			if (process.env.BAR_SHOTS) {
				await page.screenshot({ path: `${process.env.BAR_SHOTS}/${name}-${size.width}-end.png` });
				await page.evaluate(() => window.scrollTo(0, 0));
				await page.screenshot({ path: `${process.env.BAR_SHOTS}/${name}-${size.width}-top.png` });
			}
		});
	}
}

for (const mode of MODES) {
	test(`save bar at 360, ${mode}: delete is a full touch target and its icon stands out`, async ({ page, external }) => {
		void external;
		await mock(page);
		await page.setViewportSize({ width: 360, height: 800 });
		await open(page, '/e/post/tax-1405', mode);
		await settle(page);
		const remove = page.getByRole('button', { name: 'حذف', exact: true });
		const box = (await remove.boundingBox())!;
		expect(box.width).toBeGreaterThanOrEqual(44);
		expect(box.height).toBeGreaterThanOrEqual(44);

		// axe does not judge an icon's contrast, so measure it: 3:1 against the bar (WCAG 1.4.11).
		const ratio = await remove.evaluate((button) => {
			const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
			const luminance = (color: string) => {
				paint.fillStyle = color;
				paint.fillRect(0, 0, 1, 1);
				const [r, g, b] = [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3).map((v) => {
					const c = v / 255;
					return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
				});
				return 0.2126 * r + 0.7152 * g + 0.0722 * b;
			};
			const icon = luminance(getComputedStyle(button.querySelector('svg')!).color);
			const bar = luminance(getComputedStyle(button.closest('.actions')!).backgroundColor);
			return (Math.max(icon, bar) + 0.05) / (Math.min(icon, bar) + 0.05);
		});
		expect(ratio).toBeGreaterThanOrEqual(3);
		const results = await new AxeBuilder({ page }).include('.actions').analyze();
		expect(results.violations).toEqual([]);
	});
}

/** A page with several sections lists them closed; this opens one. */
const openSection = (page: Page, name: string) => page.getByRole('button', { name: new RegExp(`^${name}`) }).click();
/** A section's band, spacing and removal sit under one line at its foot. */
const sectionMore = (page: Page) => page.getByText('بیشتر: رنگ، چیدمان و حذف بخش').locator('visible=true').click();

/** A block's layout tools and looks sit under one line at its foot. */
const blockMore = (card: Locator) => card.getByText('بیشتر: ظاهر و جابه‌جایی').locator('visible=true').first().click();

test('page editor: add a block from the visual picker; page blocks only', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The conversation is the first way in; the block editor is under «فرم».
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	await page.getByRole('button', { name: /افزودن بلوک در این بخش \(بخش ۲\)/ }).click();
	const dialog = page.getByRole('dialog', { name: 'افزودن بلوک' });
	await expect(dialog.getByText('عنوان بزرگ و دکمهٔ اصلی، در آغاز صفحه.')).toBeVisible();
	await expect(dialog.getByText('سربرگ سایت')).toHaveCount(0);
	await expect(page).toHaveScreenshot('block-picker-1280-light.png');
	await dialog.getByRole('button', { name: /کارت‌ها/ }).click();
	await expect(dialog).toBeHidden();
	await expect(page.getByRole('group', { name: 'بخش ۲' }).getByRole('heading', { level: 3, name: 'کارت‌ها' })).toHaveCount(2);
});

test('page editor: saving sends operations, not the page', async ({ page, external }) => {
	void external;
	await mock(page);
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	let put = false;
	await page.route('**/v1/entities/page/about', (route) => {
		if (route.request().method() === 'PUT') put = true;
		return route.fallback();
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await sectionMore(page);
	await page.getByRole('group', { name: 'بخش ۱' }).getByRole('radio', { name: 'رنگ برند' }).check();
	await openSection(page, 'بخش ۲');
	await page.getByRole('button', { name: /افزودن بلوک در این بخش \(بخش ۲\)/ }).click();
	const dialog = page.getByRole('dialog', { name: 'افزودن بلوک' });
	await dialog.getByRole('button', { name: /کارت‌ها/ }).click();
	await expect(dialog).toBeHidden();
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({
		page_id: 'about',
		version: 2,
		ops: [
			// The block form fills the cards list as empty: the editor sends what it holds.
			{ op: 'add', parent: 'section-2', after: 'b-cards', node: { id: expect.any(String), type: 'cards', props: { items: [] } } },
			{ op: 'style', id: 'section-1', style: { surface: 'brand' } }
		]
	});
	await expect(page.getByText('ذخیره شد.')).toBeVisible();
	expect(put).toBe(false);
});

test('page editor: a section gap is sent as a style operation', async ({ page, external }) => {
	void external;
	await mock(page);
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await sectionMore(page);
	const section = page.getByRole('group', { name: 'بخش ۱' });
	const fold = section.locator('details.style', { has: page.getByText('ظاهر بخش', { exact: true }) }).first();
	await expect(fold).not.toHaveAttribute('open');
	await fold.locator(':scope > summary').click();
	const gap = fold.getByRole('combobox', { name: /فاصلهٔ میان بلوک‌ها/ });
	await gap.click();
	await page.getByRole('option', { name: 'معمولی', exact: true }).click();
	await expect(gap).toContainText('معمولی');
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({ page_id: 'about', version: 2, ops: [{ op: 'style', id: 'section-1', style: { gap: 'm' } }] });
});

test('page editor: a full width is sent as a style operation', async ({ page, external }) => {
	void external;
	// A server that serves the full width (UI primitives, gap G1); the shared mock keeps
	// today's form, so the editor's screenshots stay as they are.
	const doc = PAGE_SCHEMA.properties.doc;
	const width = choice('پهنای محتوا', ['narrow', 'full'], ['باریک، برای خواندن', 'تمام پهنا، لبه تا لبه']);
	const section = { ...X_STYLE.section, properties: { ...X_STYLE.section.properties, width } };
	const schema = {
		...PAGE_SCHEMA,
		properties: { ...PAGE_SCHEMA.properties, doc: { ...doc, 'x-style': { ...X_STYLE, section } } }
	};
	const modules = MODULES.map((m) =>
		m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m
	);
	await mock(page, { 'GET /v1/modules': modules });
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await sectionMore(page);
	const first = page.getByRole('group', { name: 'بخش ۱' });
	const fold = first.locator('details.style', { has: page.getByText('ظاهر بخش', { exact: true }) }).first();
	await expect(fold).not.toHaveAttribute('open');
	await fold.locator(':scope > summary').click();
	const choose = fold.getByRole('combobox', { name: /پهنای محتوا/ });
	await choose.click();
	await expect(page.getByRole('option', { name: 'باریک، برای خواندن', exact: true })).toBeVisible();
	await page.getByRole('option', { name: 'تمام پهنا، لبه تا لبه', exact: true }).click();
	await expect(choose).toContainText('تمام پهنا، لبه تا لبه');
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({ page_id: 'about', version: 2, ops: [{ op: 'style', id: 'section-1', style: { width: 'full' } }] });
});

test('page editor: choosing an entrance sends one style operation', async ({ page, external }) => {
	void external;
	// A server that serves the motion form (UI primitives stage 6a); the shared mock keeps
	// today's form, so the editor's screenshots stay as they are.
	const doc = PAGE_SCHEMA.properties.doc;
	const motion = {
		type: 'object',
		'x-order': ['enter', 'hover'],
		properties: {
			enter: choice('ورود به دید', ['fade', 'rise', 'zoom'], ['پیدا شدن', 'بالا آمدن', 'بزرگ شدن']),
			hover: choice('زیر نشانگر', ['lift', 'glow'], ['برخاستن', 'درخشش'])
		}
	};
	const schema = {
		...PAGE_SCHEMA,
		properties: { ...PAGE_SCHEMA.properties, doc: { ...doc, 'x-style': { ...X_STYLE, motion } } }
	};
	const modules = MODULES.map((m) =>
		m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m
	);
	await mock(page, { 'GET /v1/modules': modules });
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await blockMore(page.getByRole('group', { name: 'بخش ۱' }));
	const fold = page.locator('details.style').filter({ has: page.getByText('حرکت', { exact: true }) }).first();
	await expect(fold).not.toHaveAttribute('open');
	await fold.locator(':scope > summary').click();
	const enter = fold.getByRole('combobox', { name: /ورود به دید/ });
	await enter.click();
	await page.getByRole('option', { name: 'پیدا شدن', exact: true }).click();
	await expect(enter).toContainText('پیدا شدن');
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({ page_id: 'about', version: 2, ops: [{ op: 'style', id: 'b-hero', style: { enter: 'fade' } }] });
});

test('page editor: a heading size is sent as a style operation', async ({ page, external }) => {
	void external;
	// A server that serves a heading and its own look form (steps on a node, #670 package 1);
	// the shared mock keeps today's form and page, so the editor's screenshots stay as they are.
	const heading = {
		type: 'heading',
		label: 'تیتر',
		hint: 'یک تیتر تنها.',
		icon: 'heading',
		group: 'content',
		variants: [{ id: 'default', label: 'ساده', hint: '', description: '' }],
		schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'نوشته' } } }
	};
	const sizes = ['sm', 'md', 'lg', 'xl', '2xl', 'display'];
	const names = ['نوشتهٔ کوچک', 'نوشتهٔ معمولی', 'نوشتهٔ درشت', 'عنوان میانی', 'عنوان بزرگ', 'بزرگ‌ترین عنوان'];
	const sized = {
		type: 'object',
		'x-order': [...X_STYLE.block['x-order'], 'size'],
		properties: { ...X_STYLE.block.properties, size: choice('اندازهٔ نوشته', sizes, names) }
	};
	const doc = PAGE_SCHEMA.properties.doc;
	const schema = {
		...PAGE_SCHEMA,
		properties: {
			...PAGE_SCHEMA.properties,
			doc: { ...doc, 'x-blocks': [...doc['x-blocks'], heading], 'x-style': { ...X_STYLE, heading: sized } }
		}
	};
	const modules = MODULES.map((m) =>
		m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m
	);
	const about = structuredClone(ABOUT);
	about.doc.sections[1].blocks.push({ id: 'b-title', type: 'heading', props: { text: 'خدمات ما', level: 2 } } as never);
	await mock(page, {
		'GET /v1/modules': modules,
		'GET /v1/entities/page/about': { id: 'about', version: 2, data: about }
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	// Only the heading's card offers a size: no other block has one.
	const size = page.getByRole('combobox', { name: /اندازهٔ نوشته/ });
	const card = page.getByRole('group', { name: 'تیتر', exact: true });
	await blockMore(card);
	await card.locator('details.style').filter({ has: page.getByText('ظاهر بلوک', { exact: true }) }).locator(':scope > summary').click();
	await expect(size).toHaveCount(1);
	await size.click();
	await page.getByRole('option', { name: 'عنوان بزرگ', exact: true }).click();
	await expect(size).toContainText('عنوان بزرگ');
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({ page_id: 'about', version: 2, ops: [{ op: 'style', id: 'b-title', style: { size: '2xl' } }] });
});

test('page editor: a binding is sent as a bind operation', async ({ page, external }) => {
	void external;
	// A page with the latest posts, and a catalogue that says the posts block reads `site.posts`.
	const posts = {
		type: 'posts',
		label: 'آخرین نوشته‌ها',
		hint: 'آخرین نوشته‌های وبلاگ سایت.',
		icon: 'article',
		group: 'content',
		variants: [{ id: 'list', label: 'فهرست', hint: 'عنوان نوشته‌ها با تاریخ.', description: '' }],
		reads: { source: 'site.posts', limit_prop: 'count', default_limit: 3, where_props: [] },
		schema: { type: 'object', properties: { title: { type: ['string', 'null'], 'x-label': 'عنوان' } } }
	};
	const doc = PAGE_SCHEMA.properties.doc;
	const schema = {
		...PAGE_SCHEMA,
		properties: {
			...PAGE_SCHEMA.properties,
			doc: {
				...doc,
				'x-blocks': [...doc['x-blocks'], posts],
				'x-sources': [{ name: 'site.posts', label: 'نوشته‌های وبلاگ', filters: [], max_limit: 12 }]
			}
		}
	};
	const modules = MODULES.map((m) =>
		m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m
	);
	const about = structuredClone(ABOUT);
	about.doc.sections[1].blocks.push({ id: 'b-news', type: 'posts', props: { title: 'تازه‌ها' } } as never);
	await mock(page, {
		'GET /v1/modules': modules,
		'GET /v1/entities/page/about': { id: 'about', version: 2, data: about }
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	const fold = page.locator('details.bind').first();
	await expect(fold).not.toHaveAttribute('open');
	await fold.locator(':scope > summary').click();
	await fold.getByLabel('تعداد').fill('2');
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({
		page_id: 'about',
		version: 2,
		ops: [{ op: 'bind', id: 'b-news', bind: { from: 'site.posts', limit: 2 } }]
	});
});

test('page editor: an action is sent as an on operation', async ({ page, external }) => {
	void external;
	// A page with a contact form, and a catalogue that says the form runs an intake command.
	const form = {
		type: 'form',
		label: 'فرم',
		hint: 'فرمی که بازدیدکننده پر می‌کند و برای شما فرستاده می‌شود.',
		icon: 'file',
		group: 'content',
		variants: [{ id: 'default', label: 'معمولی', hint: 'خانه‌های فرم زیر هم، روی کادر.', description: '' }],
		acts: { target_prop: 'target', posts: ['name', 'phone', 'message', 'consent'], consent_variants: ['compact'] },
		schema: { type: 'object', properties: { target: { type: 'string', 'x-label': 'مقصد' } } }
	};
	const doc = PAGE_SCHEMA.properties.doc;
	const schema = {
		...PAGE_SCHEMA,
		properties: {
			...PAGE_SCHEMA.properties,
			doc: {
				...doc,
				'x-blocks': [...doc['x-blocks'], form],
				'x-actions': [{ command: 'lead.intake', label: 'سرنخ' }]
			}
		}
	};
	const modules = MODULES.map((m) =>
		m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m
	);
	const about = structuredClone(ABOUT);
	about.doc.sections[1].blocks.push({ id: 'b-form', type: 'form', props: { target: 'lead' } } as never);
	await mock(page, {
		'GET /v1/modules': modules,
		'GET /v1/entities/page/about': { id: 'about', version: 2, data: about }
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	const fold = page.locator('details.act').first();
	await expect(fold).not.toHaveAttribute('open');
	await fold.locator(':scope > summary').click();
	await fold.getByRole('combobox', { name: /کاری که فرم انجام می‌دهد/ }).click();
	await page.getByRole('option', { name: 'سرنخ', exact: true }).click();
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({
		page_id: 'about',
		version: 2,
		ops: [{ op: 'on', id: 'b-form', on: { submit: { command: 'lead.intake' } } }]
	});
});

/** The page schema with the layout primitives in its catalogue, as the server lists them (UI primitives stage 5b). */
function withLayout() {
	const leaf = (type: string, label: string, icon: string) => ({ type, label, icon, group: 'layout', schema: { type: 'object', properties: {} } });
	const box = (type: string, label: string, icon: string) => ({ ...leaf(type, label, icon), accepts: 'page' });
	const doc = PAGE_SCHEMA.properties.doc;
	const schema = {
		...PAGE_SCHEMA,
		properties: {
			...PAGE_SCHEMA.properties,
			doc: {
				...doc,
				'x-block-groups': [...doc['x-block-groups'].slice(0, 2), { id: 'layout', label: 'چیدمان' }, doc['x-block-groups'][2]],
				'x-blocks': [
					...doc['x-blocks'],
					box('stack', 'پشته', 'list-checks'),
					box('grid', 'شبکه', 'columns'),
					box('box', 'کادر', 'squares'),
					leaf('heading', 'تیتر', 'article'),
					leaf('button', 'دکمه', 'arrow-forward'),
					leaf('divider', 'خط جداکننده', 'menu')
				]
			}
		}
	};
	return MODULES.map((m) => (m.id === 'site' ? { ...m, entities: m.entities.map((e) => (e.type === 'page' ? { ...e, schema } : e)) } : m));
}

test('page editor: wrapping two blocks sends one wrap operation', async ({ page, external }) => {
	void external;
	const about = structuredClone(ABOUT);
	about.doc.sections[1].blocks.push({ id: 'b-more', type: 'cards', props: { title: 'و بیشتر', items: [] } } as never);
	await mock(page, {
		'GET /v1/modules': withLayout(),
		'GET /v1/entities/page/about': { id: 'about', version: 2, data: about },
		'GET /v1/settings/layout': { value: { enabled: true }, version: 1 }
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	// The page editor opens on the conversation (#653); this test works the form.
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	for (const more of await page.getByRole('group', { name: 'بخش ۲' }).getByText('بیشتر: ظاهر و جابه‌جایی').all()) await more.click();
	const section = page.getByRole('group', { name: 'بخش ۲' });
	const picks = section.getByRole('checkbox', { name: 'انتخاب' });
	await expect(picks).toHaveCount(2);
	await picks.nth(0).check();
	await picks.nth(1).check();
	await section.getByRole('group', { name: 'گذاشتن در' }).getByRole('button', { name: 'پشته' }).click();
	await expect(section.getByRole('group', { name: 'پشته' })).toBeVisible();
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({
		page_id: 'about',
		version: 2,
		ops: [{ op: 'wrap', ids: ['b-cards', 'b-more'], node: { id: expect.any(String), type: 'stack', props: {} } }]
	});
});

test('page editor: with the page builder off nothing new is offered', async ({ page, external }) => {
	void external;
	await mock(page, { 'GET /v1/modules': withLayout() });
	await page.route('**/v1/settings/layout', (route) =>
		route.fulfill({ status: 404, json: { type: 'about:blank', title: 'not found', status: 404, code: 'settings.unknown_group' } })
	);
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await expect(page.getByRole('checkbox', { name: 'انتخاب' })).toHaveCount(0);
	await expect(page.getByRole('group', { name: 'گذاشتن در' })).toHaveCount(0);
	await page.getByRole('button', { name: /افزودن بلوک در این بخش \(بخش ۱\)/ }).click();
	const dialog = page.getByRole('dialog', { name: 'افزودن بلوک' });
	for (const name of ['پشته', 'شبکه', 'کادر']) await expect(dialog.getByRole('button', { name: new RegExp(`^${name}`) })).toHaveCount(0);
	for (const name of ['تیتر', 'دکمه', 'خط جداکننده']) await expect(dialog.getByRole('button', { name: new RegExp(`^${name}`) })).toHaveCount(1);
});

test('entity list: each row has an edit button that opens it', async ({ page, external }) => {
	void external;
	await mock(page);
	await open(page, '/e/post', 'light');
	await settle(page);
	await expect(page.getByText('برای ویرایش روی هر ردیف')).toHaveCount(0);
	await page.getByRole('button', { name: 'ویرایش «دفتر تازهٔ ما در شیراز»' }).click();
	await expect(page).toHaveURL(/\/admin\/e\/post\/new-office$/);
});

test('page editor: a turn about this page shows its proposal in the preview frame, with approve and reject there', async ({ page, external }) => {
	void external;
	await mock(page, { 'GET /v1/changesets/cs1': { ...CHANGESET, changes: [{ ...CHANGESET.changes[0], page_id: 'about' }] } });
	let sent: Record<string, unknown> = {};
	await page.route('**/v1/agent/chat', (route) => {
		sent = route.request().postDataJSON();
		return route.fulfill({ json: API['POST /v1/agent/chat'] });
	});
	await page.route('**/v1/changesets/cs1/preview/about', (route) =>
		route.fulfill({
			contentType: 'text/html',
			body: '<!doctype html><html lang="fa" dir="rtl"><body style="font-family:sans-serif;margin:1.5rem"><h1>ما را بشناسید</h1><p>پیشنهاد دستیار برای این صفحه.</p></body></html>'
		})
	);
	await page.setViewportSize({ width: 1280, height: 900 });
	await open(page, '/e/page/about', 'light');
	await settle(page);
	const ways = page.getByRole('group', { name: 'شیوهٔ ویرایش' });
	await expect(ways.getByRole('button', { name: 'گفت‌وگو' })).toHaveAttribute('aria-pressed', 'true');
	const box = page.getByRole('textbox', { name: 'پیام شما' });
	await box.fill('عنوان این صفحه را گرم‌تر کن');
	await box.press('Enter');
	await expect.poll(() => sent.context).toEqual({ type: 'page', id: 'about' });
	await expect(page.getByRole('heading', { name: 'پیشنهاد دستیار' })).toBeVisible();
	await page.frameLocator('iframe[data-preview-mode]').getByRole('heading', { name: 'ما را بشناسید' }).waitFor();
	await expect(page.getByRole('button', { name: 'تأیید و انتشار' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'رد', exact: true })).toBeVisible();
	await expect(page).toHaveScreenshot('page-editor-proposal-1280-light.png', { fullPage: true });
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

// --- pieces (UI primitives stage 5c-2) ----------------------------------------

/** A stored piece version as `GET /v1/entities/composition` lists it. */
function pieceRow(version: number) {
	return {
		id: `piece-${version}`,
		version: 1,
		data: {
			type: 'lib_price',
			version,
			label: 'ردیف قیمت',
			hint: 'یک کادر با تیتر و تصویر',
			description: '',
			region: 'page',
			schema: { type: 'object', properties: { title: { type: 'string', maxLength: 160, 'x-label': 'عنوان' } } },
			variants: [{ id: 'card', label: 'کارت', body: { id: 'box', type: 'box', props: {} } }],
			slots: [{ name: 'media', label: 'جای تصویر', accepts: ['image'], max: 1 }],
			fixtures: [{ title: 'قیمت‌ها' }]
		}
	};
}
const notFound = { status: 404, json: { type: 'about:blank', title: 'not found', status: 404, code: 'settings.unknown_group' } };

test('page editor: placing a piece sends one add with a version', async ({ page, external }) => {
	void external;
	await mock(page, {
		'GET /v1/modules': withLayout(),
		'GET /v1/settings/layout': { value: { enabled: true }, version: 1 },
		'GET /v1/entities/composition': { items: [pieceRow(1)], next: null }
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await page.getByRole('button', { name: /افزودن بلوک در این بخش \(بخش ۱\)/ }).click();
	const dialog = page.getByRole('dialog', { name: 'افزودن بلوک' });
	await expect(dialog.getByRole('region', { name: 'قطعه‌های سایت' })).toBeVisible();
	await dialog.getByRole('button', { name: /^ردیف قیمت/ }).click();
	await expect(page.getByRole('group', { name: 'بخش ۱' }).getByRole('heading', { name: /ردیف قیمت · نسخهٔ ۱/ })).toBeVisible();
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({
		page_id: 'about',
		version: 2,
		ops: [
			{
				op: 'add',
				parent: 'section-1',
				after: 'b-hero',
				node: {
					id: expect.any(String),
					type: 'lib_price',
					version: 1,
					props: { title: 'قیمت‌ها' },
					children: [{ id: expect.any(String), type: 'slot', props: { name: 'media' } }]
				}
			}
		]
	});
});

test('page editor: converting a hero sends one pin', async ({ page, external }) => {
	void external;
	await mock(page, {
		'GET /v1/modules': withLayout(),
		'GET /v1/settings/layout': { value: { enabled: true }, version: 1 },
		'GET /v1/entities/composition': { items: [], next: null },
		'GET /v1/compositions/shipped': [{ type: 'hero', version: 2, label: 'بنر بالای صفحه', variants: ['centered', 'split', 'plain'] }]
	});
	let body: Record<string, unknown> | null = null;
	await page.route('**/v1/commands/page.change', (route) => {
		body = route.request().postDataJSON();
		return route.fulfill({ json: { id: 'about', version: 3 } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await blockMore(page.getByRole('group', { name: 'بنر بالای صفحه' }));
	await page.getByRole('button', { name: 'نسخهٔ چیدمانی' }).click();
	await expect(page.getByRole('button', { name: 'بازگشت به قالب' })).toBeVisible();
	await page.getByRole('button', { name: 'ذخیره', exact: true }).click();
	await expect.poll(() => body).not.toBeNull();
	expect(body).toEqual({ page_id: 'about', version: 2, ops: [{ op: 'pin', id: 'b-hero', version: 2 }] });
});

test('page editor: with the page builder off no piece is offered', async ({ page, external }) => {
	void external;
	let listed = false;
	await mock(page, { 'GET /v1/modules': withLayout() });
	await page.route('**/v1/settings/layout', (route) => route.fulfill(notFound));
	await page.route('**/v1/entities/composition**', (route) => {
		listed = true;
		return route.fulfill({ json: { items: [pieceRow(1)], next: null } });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۱');
	await page.getByRole('button', { name: /افزودن بلوک در این بخش \(بخش ۱\)/ }).click();
	const dialog = page.getByRole('dialog', { name: 'افزودن بلوک' });
	await expect(dialog.getByRole('button', { name: /^تیتر/ })).toBeVisible();
	await expect(dialog.getByRole('region', { name: 'قطعه‌های سایت' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'ذخیره به‌عنوان قطعه' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'ذخیره به‌عنوان الگوی صفحه' })).toHaveCount(0);
	expect(listed).toBe(false);
});

test('page editor: update available opens one changeset for every page', async ({ page, external }) => {
	void external;
	const about = structuredClone(ABOUT);
	const instance = (version: number) => ({ id: 'pr1', type: 'lib_price', version, props: { title: 'قیمت‌ها' }, children: [{ id: 'pr1-media', type: 'slot', props: { name: 'media' }, children: [] }] });
	about.doc.sections[1].blocks.push(instance(1) as never);
	const after = structuredClone(about);
	(after.doc.sections[1].blocks[1] as unknown as { version: number }).version = 2;
	const changeset = {
		id: 'cs-adopt',
		status: 'proposed',
		summary: 'به‌روزرسانی «ردیف قیمت» به نسخهٔ 2 در 3 صفحه',
		ops: [{ command: 'page.change', input: { page_id: 'about', version: 2, ops: [{ op: 'pin', id: 'pr1', version: 2 }] } }],
		changes: [{ page_id: 'about', slug: 'about', base_version: 2, before: about, after }],
		stale: false
	};
	await mock(page, {
		'GET /v1/modules': withLayout(),
		'GET /v1/entities/page/about': { id: 'about', version: 2, data: about },
		'GET /v1/settings/layout': { value: { enabled: true }, version: 1 },
		'GET /v1/entities/composition': { items: [pieceRow(1), pieceRow(2)], next: null }
	});
	let adopt: Record<string, unknown> | null = null;
	await page.route('**/v1/compositions/lib_price/adopt', (route) => {
		adopt = route.request().postDataJSON();
		return route.fulfill({ json: changeset });
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	const newer = page.getByRole('group', { name: 'نسخهٔ تازه‌تر هست' });
	await expect(newer).toContainText('نسخهٔ ۲');
	await newer.getByRole('button', { name: 'همهٔ صفحه‌ها' }).click();
	await expect.poll(() => adopt).toEqual({ to: 2 });
	const card = page.getByRole('article', { name: changeset.summary });
	await expect(card).toBeVisible();
	await expect(card.getByTestId('pin-pr1')).toContainText('نسخهٔ ۱ به ۲');
	await expect(card.getByRole('link', { name: 'پیش‌نمایش' })).toHaveAttribute('href', '/v1/changesets/cs-adopt/preview/about');
});

test('page editor: a tick box partly under the save bar answers the press', async ({ page, external }) => {
	void external;
	await mock(page, {
		'GET /v1/modules': withLayout(),
		'GET /v1/settings/layout': { value: { enabled: true }, version: 1 }
	});
	await open(page, '/e/page/about', 'light');
	await settle(page);
	await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();
	await openSection(page, 'بخش ۲');
	const section = page.getByRole('group', { name: 'بخش ۲' });
	for (const more of await section.getByText('بیشتر: ظاهر و جابه‌جایی').all()) await more.click();
	const pick = section.getByRole('checkbox', { name: 'انتخاب' }).first();
	// The box's lower half goes under the bar.
	await pick.evaluate((e) => {
		const r = e.getBoundingClientRect();
		window.scrollBy(0, r.top + r.height / 2 - document.querySelector('form .actions')!.getBoundingClientRect().top);
	});
	const box = (await pick.boundingBox())!;
	await page.mouse.click(box.x + box.width / 2, box.y + 3);
	await expect(pick).toBeChecked();
});
