import type { CatalogEntry } from '$lib/components/catalog';
import ViewTreeFixture from './ViewTreeFixture.svelte';

export const entry: CatalogEntry = {
	id: 'view-section',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'بخش نما',
	summary: 'A titled part of a screen: a visible level 2 heading, an optional link to the full screen at the end of the heading row, then the views it holds. The section is a region named by its heading. The link is an address under the dashboard, never another site.',
	component: ViewTreeFixture,
	definition: 'view-section',
	variants: ['section'],
	slots: [],
	reads: ['--space-gap-inline', '--space-gap-stack', '--font-size-lg', '--size-touch', '--color-text-default', '--color-text-brand'],
	phone: 'The heading and the link share one row and wrap to two when they do not fit; the link is as tall as any control.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'The link is one tab stop, after the heading and before what the section holds.',
	fixtures: [
		{
			id: 'with-link',
			label: 'با پیوند به صفحهٔ کامل',
			props: {
				node: {
					id: 'with-link',
					type: 'view-section',
					props: { title: 'پول و مصرف', href: '/usage', more: 'گزارش مصرف' },
					children: [{ id: 'available', type: 'stat-card', props: { label: 'قابل استفاده', value: 250000, format: 'rial', compare: false } }]
				}
			}
		},
		{
			id: 'plain',
			label: 'فقط عنوان',
			props: { node: { id: 'plain', type: 'view-section', props: { title: 'سرورها و سایت‌ها' } } }
		}
	]
};
