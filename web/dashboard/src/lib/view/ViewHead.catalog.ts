import type { CatalogEntry } from '$lib/components/catalog';
import ViewTreeFixture from './ViewTreeFixture.svelte';

export const entry: CatalogEntry = {
	id: "view-head",
	kind: "pattern",
	surface: "dashboard",
	version: "1.0.0",
	title: "سرصفحه",
	summary: "A page's title, one line of description and its buttons, drawn from a screen document. It is the document's first view and its only level 1 heading.",
	component: ViewTreeFixture,
	definition: 'view-head',
	variants: ['head'],
	slots: [],
	reads: ["--space-gap-stack", "--font-size-xl", "--color-text-brand"],
	phone: "The buttons wrap under the title.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "The buttons are tab stops after the title, in the order the document gives.",
	fixtures: [
  {
    "id": "with-action",
    "label": "عنوان و دکمه",
    "props": {
      "node": {
        "id": "with-action",
        "type": "view-head",
        "props": {
          "title": "دسته‌های کالا",
          "description": "کالاها را دسته‌بندی کنید."
        },
        "children": [
          {
            "id": "new",
            "type": "view-action",
            "props": {
              "label": "دستهٔ تازه",
              "href": "/shop/categories/new",
              "may": "shop_category:write",
              "icon": "plus"
            }
          }
        ]
      }
    }
  }
]
};
