import type { CatalogEntry } from '$lib/components/catalog';
import ViewTreeFixture from './ViewTreeFixture.svelte';

export const entry: CatalogEntry = {
	id: 'record-view',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نمای رکورد',
	summary: "One record's form with its version history, or only its text where it may not be changed, drawn from a screen document over `entities.row`.",
	component: ViewTreeFixture,
	definition: 'record-view',
	variants: ['record'],
	slots: [],
	reads: ['--space-gap-section', '--space-inset-card', '--color-surface-raised', '--color-border-default', '--radius-card', '--color-state-info'],
	phone: 'The history stands under the form; from 64rem beside it.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The form's fields and buttons in order, then each version's restore button.",
	fixtures: [
	{
		"id": "one-request",
		"label": "یک درخواست",
		"props": {
			"node": {
				"bind": {
					"from": "entities.row",
					"where": {
						"type": "shop_request"
					}
				},
				"id": "one",
				"props": null,
				"type": "record-view"
			}
		}
	}
]
};
