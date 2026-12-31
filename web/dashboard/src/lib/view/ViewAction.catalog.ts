import type { CatalogEntry } from '$lib/components/catalog';
import ViewAction from './ViewAction.svelte';

export const entry: CatalogEntry = {
	id: "view-action",
	kind: "pattern",
	surface: "dashboard",
	version: "1.0.0",
	title: "دکمه",
	summary: "A button that goes to a page of this dashboard. An action that needs a right is not drawn without it, nor on a screen that is only read.",
	component: ViewAction,
	definition: 'view-action',
	variants: ['action'],
	slots: [],
	reads: ["--size-touch", "--radius-control", "--color-surface-inverse", "--color-text-on-inverse"],
	phone: "As tall as any control.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "One tab stop; Enter or Space goes.",
	fixtures: [
  {
    "id": "new",
    "label": "دکمهٔ تازه",
    "props": {
      "label": "دستهٔ تازه",
      "href": "/shop/categories/new",
      "may": "shop_category:write",
      "icon": "plus"
    }
  }
]
};
