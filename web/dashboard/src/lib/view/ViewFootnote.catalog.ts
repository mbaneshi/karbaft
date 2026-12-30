import type { CatalogEntry } from '$lib/components/catalog';
import ViewFootnote from './ViewFootnote.svelte';

export const entry: CatalogEntry = {
	id: 'view-footnote',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پانوشت صفحه',
	summary: "A short note under a screen's content, in small muted text.",
	component: ViewFootnote,
	definition: 'view-footnote',
	variants: ['footnote'],
	slots: [],
	reads: ["--space-gap-stack", "--font-size-sm", "--color-text-muted"],
	phone: "Wraps as any paragraph.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Not focusable.",
	fixtures: [
  {
    "id": "note",
    "label": "یک یادداشت",
    "props": {
      "text": "شمارش بدون کوکی و بدون ردگیری بازدیدکننده‌هاست."
    }
  }
]
};
