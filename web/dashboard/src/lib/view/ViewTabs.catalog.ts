import type { CatalogEntry } from '$lib/components/catalog';
import ViewTabs from './ViewTabs.svelte';

export const entry: CatalogEntry = {
	id: 'view-tabs',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'زبانه‌های صفحه',
	summary: "A row of links to the pages of one area; the open one is marked with aria-current and a line under it. Each link is an address under the dashboard and carries the address's query.",
	component: ViewTabs,
	definition: 'view-tabs',
	variants: ['tabs'],
	slots: [],
	reads: ["--space-gap-stack", "--size-touch", "--color-border-default", "--color-text-muted", "--color-text-brand"],
	phone: "The row scrolls sideways when the links do not fit.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Each link is one tab stop, in the row's order.",
	fixtures: [
  {
    "id": "current",
    "label": "با صفحهٔ جاری",
    "props": {
      "label": "بخش‌های بازدید",
      "links": [
        {
          "label": "نمای کلی",
          "href": "/bazdid"
        },
        {
          "label": "صفحه‌ها",
          "href": "/bazdid/pages"
        }
      ],
      "current": "/bazdid"
    }
  },
  {
    "id": "plain",
    "label": "بدون صفحهٔ جاری",
    "props": {
      "label": "بخش‌های بازدید",
      "links": [
        {
          "label": "نمای کلی",
          "href": "/bazdid"
        },
        {
          "label": "صفحه‌ها",
          "href": "/bazdid/pages"
        }
      ]
    }
  }
]
};
