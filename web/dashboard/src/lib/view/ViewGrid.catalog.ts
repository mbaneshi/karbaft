import type { CatalogEntry } from '$lib/components/catalog';
import ViewTreeFixture from './ViewTreeFixture.svelte';

const card = (id: string, label: string, value: number, previous: number, extra: Record<string, unknown> = {}) => ({
	id,
	type: 'stat-card',
	props: { label, value, previous, ...extra }
});

export const entry: CatalogEntry = {
	id: 'view-grid',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'شبکهٔ نما',
	summary: "Views in equal columns; `card` fits four across a wide screen and two on a phone (Bazdid's totals), `wide` fewer and wider. Its room is a named step, never a raw value. With a bind to a public source it repeats its one child per item.",
	component: ViewTreeFixture,
	definition: 'view-grid',
	variants: ['grid'],
	slots: [],
	reads: ['--space-gap-inline', '--space-gap-stack', '--space-gap-section'],
	phone: 'Columns fold as the screen narrows: two `card` columns on a phone, one `wide` column.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [
		{
			id: 'four-cards',
			label: 'چهار کارت در شبکه',
			props: {
				node: {
					id: 'four-cards',
					type: 'view-grid',
					props: { gap: 'm', min: 'card' },
					children: [
						card('visitors', 'بازدیدکنندگان', 2086, 1740),
						card('views', 'بازدیدها', 3410, 3020),
						card('avg', 'میانگین زمان بازدید', 125, 140, { format: 'duration' }),
						card('bounce', 'نرخ پرش', 0.38, 0.45, { format: 'percent', better: 'down' })
					]
				}
			}
		}
	]
};
