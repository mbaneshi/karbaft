import type { CatalogEntry } from './catalog';
import Sheet from './Sheet.svelte';
import story from './Sheet.story.svelte';

export const entry: CatalogEntry = {
	id: 'sheet',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'برگهٔ کناری',
	summary: 'A panel that slides in over the page (Bits UI dialog): from the inline end, the inline start (the menu drawer) or the bottom. Focus is trapped and returned.',
	component: Sheet,
	props: [
		{ name: 'open', type: 'boolean', doc: 'Bindable; closed by default.' },
		{ name: 'title', type: 'string', required: true, doc: 'The heading and the accessible name.' },
		{ name: 'side', type: "'start' | 'end' | 'bottom'", doc: 'Default `end`; `end` becomes a bottom sheet under 768 px.' },
		{ name: 'hideTitle', type: 'boolean', doc: 'Keep the title for screen readers only.' },
		{ name: 'onclosefocus', type: '(e: Event) => void', doc: 'Called as focus is about to return to the opener; `preventDefault` to send it elsewhere, as when the opener was drawn anew.' }
	],
	variants: ['end', 'start', 'bottom'],
	slots: ['children', 'actions'],
	reads: ['--color-overlay-scrim', '--color-surface-raised', '--color-border-default', '--shadow-overlay', '--radius-card', '--space-inset-card', '--z-overlay'],
	phone: '`end` and `bottom` open from the bottom, at most 85 % of the screen high; `start` stays a narrow drawer from the side.',
	motion: { none: 'Appears and disappears at once.', full: 'Appears and disappears at once.' },
	permissions: [],
	keyboard: 'Tab stays inside; Escape closes and focus returns to the button that opened it.',
	fixtures: [
		{
			id: 'end',
			label: 'از کنار (در گوشی از پایین)',
			story,
			overlay: true,
			props: { triggerLabel: 'جزئیات نوبت', title: 'نوبت سه‌شنبه', side: 'end', body: 'ساعت ۱۰ صبح، با دکتر رضایی.', action: 'تأیید نوبت' }
		},
		{
			id: 'start',
			label: 'از آغاز سطر (منو)',
			story,
			overlay: true,
			props: { triggerLabel: 'باز کردن منو', title: 'منو', side: 'start', body: 'پیشخوان، مشتری‌ها، نوبت‌ها، تنظیمات.' }
		},
		{
			id: 'bottom',
			label: 'از پایین',
			story,
			overlay: true,
			props: { triggerLabel: 'پالایش فهرست', title: 'پالایش', side: 'bottom', body: 'فقط نوبت‌های این هفته را نشان بده.', action: 'اعمال' }
		}
	]
};
