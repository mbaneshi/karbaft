import type { CatalogEntry } from '$lib/components/catalog';
import ViewNotice from './ViewNotice.svelte';

export const entry: CatalogEntry = {
	id: 'view-notice',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'اعلان',
	summary: "One sentence a page says about itself, its edge coloured by how much it matters.",
	component: ViewNotice,
	definition: 'view-notice',
	variants: ['notice'],
	slots: [],
	reads: ["--space-gap-stack", "--space-inset-card", "--color-surface-raised", "--color-border-default", "--radius-card", "--color-state-info", "--color-state-success", "--color-state-warning", "--color-state-danger"],
	phone: "Wraps as any paragraph.",
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: "Not focusable.",
	fixtures: [
  {
    "id": "note",
    "label": "سفارش‌ها هر ساعت تازه می‌شوند.",
    "props": {
      "tone": "info",
      "text": "سفارش‌ها هر ساعت تازه می‌شوند."
    }
  },
  {
    "id": "warning",
    "label": "تا روش ارسال نباشد سفارشی ثبت نمی‌شود.",
    "props": {
      "tone": "warning",
      "text": "تا روش ارسال نباشد سفارشی ثبت نمی‌شود."
    }
  }
]
};
