import type { CatalogEntry } from '$lib/components/catalog';
import ViewRange from './ViewRange.svelte';

export const entry: CatalogEntry = {
	id: 'view-range',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'بازهٔ تاریخ',
	summary: "One date range for a screen: a preset or a Jalali range of days, and optionally a switch for the previous period. It reads the address and writes its change back to it.",
	component: ViewRange,
	definition: 'view-range',
	variants: ['range'],
	slots: [],
	reads: ["--space-gap-stack", "--space-gap-inline", "--size-touch"],
	phone: "The controls wrap onto their own lines.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The preset, the day picker and the switch are one tab stop each, in that order.",
	fixtures: [
  {
    "id": "compare",
    "label": "با مقایسه",
    "props": {
      "label": "بازه",
      "compare": true
    }
  },
  {
    "id": "plain",
    "label": "بدون مقایسه",
    "props": {
      "label": "بازه"
    }
  }
]
};
