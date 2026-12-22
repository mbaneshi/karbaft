import type { CatalogEntry } from '$lib/components/catalog';
import type { StatusRow } from './operatorItems';
import StatusList from './StatusList.svelte';

const EMPTY = { emptyTitle: 'هنوز سروری گزارش نداده است.', emptyText: 'وقتی نخستین سرور گزارش بدهد، این‌جا نشان داده می‌شود.' };

const ROWS: StatusRow[] = [
	{ key: 'host:mizban-1', title: 'mizban-1', ltr: true, sub: '۲ سایت، ۱ سایت آماده نیست', state: 'سالم', tone: 'success', when: '۲ دقیقه پیش' },
	{ key: 'host:mizban-2', title: 'mizban-2', ltr: true, sub: '۱ سایت', state: 'بی‌خبر', tone: 'warning', when: '۳ ساعت پیش' },
	{ key: 'site:mizban-1:noor', title: 'noor.example.ir', ltr: true, sub: 'mizban-1', subLtr: true, state: 'آماده نیست', tone: 'danger', when: '۲ دقیقه پیش' },
	{ key: 'site:mizban-2:sina', title: 'sina.example.ir', ltr: true, sub: 'mizban-2', subLtr: true, state: 'نامعلوم', tone: 'neutral', when: '۳ ساعت پیش' },
	{ key: 'site:mizban-1:lab', title: 'lab.example.ir', ltr: true, sub: 'mizban-1', subLtr: true, state: 'آماده', tone: 'success', when: '۲ دقیقه پیش' }
];

export const entry: CatalogEntry = {
	id: 'host-list',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست سرورها و سایت‌ها',
	summary: 'A short list of every host and every site it reported, each with its state in words and its last report as an age; the hosts first, then the sites, the ones that are not ready first. Host names and domains are drawn left to right. Only the first rows show, the rest is a count.',
	component: StatusList,
	definition: 'host-list',
	variants: ['list'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-text-muted', '--color-state-success', '--color-state-warning', '--color-state-danger', '--radius-card', '--space-inset-card', '--font-size-sm'],
	data: { shape: 'records', fields: 'entries: StatusRow[]; count: number', source: 'GET /v1/fleet/status (fleet.FleetStatus), through the read fleet.status' },
	phone: 'One column at every width: the name and its state on the first line, the second line and the age under them.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: ['fleet:read, and only on the control room'],
	fixtures: [
		{ id: 'hosts', label: 'دو سرور و سه سایت', props: { entries: ROWS, count: 5, limit: 12, ...EMPTY } },
		{ id: 'empty', label: 'خالی', props: { entries: [], count: 0, ...EMPTY } }
	]
};
