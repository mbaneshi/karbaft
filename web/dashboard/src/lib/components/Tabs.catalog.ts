import type { CatalogEntry } from './catalog';
import Tabs from './Tabs.svelte';
import { panelText } from './catalogSnippets.svelte';

export const entry: CatalogEntry = {
	id: 'tabs',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'زبانه‌ها',
	summary: 'Views of one thing, side by side (Bits UI tabs). The arrows follow the reading direction.',
	component: Tabs,
	props: [
		{ name: 'items', type: '{ value: string; label: string; disabled?: boolean }[]', required: true, doc: 'The tabs, in order.' },
		{ name: 'label', type: 'string', required: true, doc: 'The accessible name of the tab list.' },
		{ name: 'value', type: 'string', doc: 'Bindable; the first tab by default.' }
	],
	variants: ['plain', 'with a disabled tab'],
	slots: ['panel(value)'],
	reads: ['--color-border-default', '--color-text-brand', '--color-text-muted', '--size-touch', '--space-gap-stack'],
	phone: 'The tab list scrolls sideways when it does not fit.',
	motion: { none: 'The panel changes at once.', full: 'The panel changes at once.' },
	permissions: [],
	keyboard: 'Arrows move between tabs (right is the previous tab in RTL); Tab goes into the panel.',
	fixtures: [
		{
			id: 'plain',
			label: 'سه زبانه',
			props: {
				label: 'بخش‌های مشتری',
				items: [
					{ value: 'info', label: 'مشخصات' },
					{ value: 'visits', label: 'نوبت‌ها' },
					{ value: 'bills', label: 'صورتحساب‌ها', disabled: true }
				],
				panel: panelText({ info: 'نام، تلفن و نشانی مشتری.', visits: 'نوبت‌های گذشته و آینده.', bills: '' })
			}
		}
	]
};
