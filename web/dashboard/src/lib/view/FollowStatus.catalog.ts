import type { CatalogEntry } from '$lib/components/catalog';
import FollowStatus from './FollowStatus.svelte';

export const entry: CatalogEntry = {
	id: 'follow-status',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'وضعیت دنبال کردن',
	summary: "The head of a screen that follows its read: following or paused, the time of the last answer, and what it holds.",
	component: FollowStatus,
	definition: 'follow-status',
	variants: ['follow'],
	slots: ['children'],
	reads: ["--space-gap-stack", "--font-size-sm", "--color-text-muted", "--color-text-default", "--color-state-success"],
	phone: "The line wraps under the description.",
	motion: { none: 'A still dot.', full: 'A soft ring round the dot while following.' },
	permissions: [],
	keyboard: "Not focusable.",
	fixtures: [
  {
    "id": "on",
    "label": "زنده",
    "props": {
      "label": "بازدیدکنندگان هم‌اکنون",
      "description": "بازدیدکنندگانی که در ۵ دقیقهٔ گذشته دیده شده‌اند.",
      "following": true,
      "updated": "به‌روز شده: ۱۰:۳۰",
      "on": "زنده",
      "hint": "هر ۱۵ ثانیه خودکار تازه می‌شود",
      "off": "متوقف",
      "paused": "تازه‌سازی تا بازگشت به این تب متوقف است."
    }
  },
  {
    "id": "off",
    "label": "متوقف",
    "props": {
      "label": "بازدیدکنندگان هم‌اکنون",
      "description": "بازدیدکنندگانی که در ۵ دقیقهٔ گذشته دیده شده‌اند.",
      "following": false,
      "updated": "به‌روز شده: ۱۰:۳۰",
      "on": "زنده",
      "hint": "هر ۱۵ ثانیه خودکار تازه می‌شود",
      "off": "متوقف",
      "paused": "تازه‌سازی تا بازگشت به این تب متوقف است."
    }
  }
]
};
