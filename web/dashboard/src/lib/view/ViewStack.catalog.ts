import type { CatalogEntry } from '$lib/components/catalog';
import ViewTreeFixture from './ViewTreeFixture.svelte';

const card = (id: string, label: string, value: number, previous: number) => ({ id, type: 'stat-card', props: { label, value, previous } });

export const entry: CatalogEntry = {
	id: 'view-stack',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پشتهٔ نما',
	summary: 'Views under each other, or side by side from the tablet screen up; its room is a named step (s, m, l), never a raw value. With a bind to a public source it repeats its one child per item.',
	component: ViewTreeFixture,
	definition: 'view-stack',
	variants: ['stack'],
	slots: [],
	reads: ['--space-gap-inline', '--space-gap-stack', '--space-gap-section'],
	phone: 'Always one column on a phone; `row-from-tablet` puts the views side by side from 48rem up.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{
			id: 'two-cards',
			label: 'دو کارت زیر هم',
			props: {
				node: {
					id: 'two-cards',
					type: 'view-stack',
					props: { gap: 'm' },
					children: [card('visitors', 'بازدیدکنندگان', 2086, 1740), card('views', 'بازدیدها', 3410, 3020)]
				}
			}
		}
	]
};
