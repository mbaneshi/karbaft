import type { CatalogEntry } from '$lib/components/catalog';
import ViewMap from './ViewMap.svelte';

export const entry: CatalogEntry = {
	id: 'view-map',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'نقشه',
	summary: "Numbers by country on a map of the world and, where there is a map of the site's own country, by province in a second tab. The maps' shapes load only when drawn.",
	component: ViewMap,
	definition: 'view-map',
	variants: ['map'],
	slots: [],
	reads: ['--space-gap-stack', '--font-size-lg', '--font-size-sm', '--color-text-muted'],
	phone: 'The map scales to the width.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'The tabs, then the map: one tab stop, arrows walk the regions with data.',
	fixtures: [
  {
    "id": "world",
    "label": "جهان و کشورِ سایت",
    "props": {
      "title": "روی نقشه",
      "measure": "بازدید",
      "data": [
        {
          "key": "IR",
          "value": 4300
        },
        {
          "key": "US",
          "value": 490
        },
        {
          "key": "DE",
          "value": 120
        }
      ],
      "inside": [
        {
          "key": "IR-23",
          "value": 3200
        },
        {
          "key": "IR-10",
          "value": 1100
        }
      ]
    }
  },
  {
    "id": "empty",
    "label": "خالی با دلیل",
    "props": {
      "title": "نقشهٔ بی‌داده",
      "measure": "بازدید",
      "data": [],
      "emptyTitle": "در این بازه داده‌ای نیست"
    }
  },
  {
    "id": "error",
    "label": "خطا",
    "props": {
      "title": "نقشه با خطا",
      "measure": "بازدید",
      "data": null,
      "status": "error",
      "error": "ارتباط با سرور برقرار نشد."
    }
  }
]
};
