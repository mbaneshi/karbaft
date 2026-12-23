import type { CatalogEntry } from '$lib/components/catalog';
import type { StatusRow } from './operatorItems';
import StatusList from './StatusList.svelte';

const EMPTY = { emptyTitle: 'درخواستی در جریان نیست.', emptyText: 'درخواست‌های آماده و متوقف در «ساخت دمو» هستند.' };

const ROWS: StatusRow[] = [
	{ key: 'r1', title: 'demo-lab', ltr: true, sub: 'کلینیک لبخند', state: 'در انتظار تأیید', tone: 'neutral', when: '۱۷ آذر ۱۴۰۵، ۹:۰۰' },
	{ key: 'r2', title: 'demo-noor', ltr: true, sub: 'سالن زیبایی نور', state: 'در حال ساخت', tone: 'info', when: '۱۷ آذر ۱۴۰۵، ۷:۴۰' },
	{ key: 'r3', title: 'demo-rose', ltr: true, sub: 'دفتر وکالت رز', state: 'پیوند نرسید', tone: 'danger', when: '۱۶ آذر ۱۴۰۵، ۱۲:۰۰' },
	{ key: 'r4', title: 'demo-park', ltr: true, sub: 'فروشگاه پارک', state: 'ناموفق', tone: 'danger', when: '۱۵ آذر ۱۴۰۵، ۱۳:۳۰' }
];

export const entry: CatalogEntry = {
	id: 'request-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست درخواست‌های سایت',
	summary: "A short list of the site requests in progress: the site's name (left to right), the business, the state in words and when it last changed. One that waits for the operator's accept comes first. A row holds no phone number and no city. Only the first rows show, the rest is a count.",
	component: StatusList,
	definition: 'request-list',
	variants: ['list'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-text-muted', '--color-state-info', '--color-state-danger', '--radius-card', '--space-inset-card', '--font-size-sm'],
	data: { shape: 'records', fields: 'entries: StatusRow[]; count: number', source: 'GET /v1/entities/fleet_site_request (fleet.SiteRequest), through the read fleet.requests' },
	phone: 'One column at every width: the site and its state on the first line, the business and the date under them.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: ['fleet_site_request:read'],
	fixtures: [
		{ id: 'requests', label: 'چهار درخواست، هر کدام در یک وضعیت', props: { entries: ROWS, count: 4, ...EMPTY } },
		{ id: 'empty', label: 'خالی', props: { entries: [], count: 0, ...EMPTY } }
	]
};
