import type { CatalogEntry } from '$lib/components/catalog';
import type { StatusRow } from './operatorItems';
import StatusList from './StatusList.svelte';

const EMPTY = { emptyTitle: 'چیزی منتظر تصمیم شما نیست.', emptyText: 'هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید.' };

const ROWS: StatusRow[] = [
	{ key: 'proposal:p1', title: 'افزودن یک پرسش تازه به پرسش‌های پرتکرار', sub: 'پیشنهاد دستیار', when: '۱۵ آذر ۱۴۰۵، ۱۳:۳۰' },
	{ key: 'changeset:c1', title: 'تیتر تازه برای صفحهٔ اصلی', sub: 'تغییر صفحه', when: '۱۶ آذر ۱۴۰۵، ۱۲:۰۰' },
	{ key: 'crm_outreach_draft:d1', title: 'پیام پیگیری برای کلینیک لبخند', sub: 'پیام آمادهٔ ارسال', state: 'از محتوای بیرونی', tone: 'warning', when: '۱۷ آذر ۱۴۰۵، ۹:۰۰' }
];

export const entry: CatalogEntry = {
	id: 'inbox-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست منتظر تصمیم',
	summary: 'A short list of what waits for a decision, as the inbox lists it: a summary, its source, when it was filed, and a mark on content from outside. Only the first rows show, the rest is a count. Every value is drawn as text. The empty state shows only when no part of the list is missing.',
	component: StatusList,
	definition: 'inbox-list',
	variants: ['list'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-text-muted', '--color-state-warning', '--radius-card', '--space-inset-card', '--font-size-sm'],
	data: { shape: 'records', fields: 'entries: StatusRow[]; count: number; note: string | null', source: 'GET /v1/inbox (inbox.InboxView), through the read inbox.waiting' },
	phone: 'One column at every width: the summary and its mark on the first line, the source and the date under them; a long summary wraps.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: ['signed in; each source lists only what the person may read'],
	fixtures: [
		{ id: 'waiting', label: 'سه مورد منتظر تصمیم', props: { entries: ROWS, count: 3, ...EMPTY } },
		{ id: 'more', label: 'نخستین ردیف‌ها، با شمار بقیه', props: { entries: ROWS, count: 9, limit: 2, ...EMPTY } },
		{ id: 'partial', label: 'بخشی از فهرست در دسترس نیست', props: { entries: [], count: 0, note: 'بخشی از فهرست در دسترس نیست.', ...EMPTY } },
		{ id: 'empty', label: 'خالی', props: { entries: [], count: 0, ...EMPTY } }
	]
};
