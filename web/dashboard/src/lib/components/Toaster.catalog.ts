import type { CatalogEntry } from './catalog';
import Toaster from './Toaster.svelte';
import story from './Toaster.story.svelte';

export const entry: CatalogEntry = {
	id: 'toaster',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'اعلان‌ها',
	summary:
		'Short, non-blocking notices from the toast store (`toasts.show(text, tone, ms)`). The frame mounts the one toaster; screens call the store. Errors are announced at once (role alert), the rest politely.',
	component: Toaster,
	props: [],
	variants: ['info', 'success', 'danger'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-state-info', '--color-state-success', '--color-state-danger', '--radius-control', '--shadow-overlay', '--z-toast'],
	data: {
		shape: 'records',
		fields: '`Toast { id, text, tone: info | success | danger }` from the toast store; `ms` closes it after that long (default 5000, 0 keeps it until closed)',
		source: 'toast.svelte.ts'
	},
	phone: 'At the bottom inline start, at most the screen width less 2 rem; toasts stack upwards.',
	motion: { none: 'Appears and disappears at once.', full: 'Appears and disappears at once.' },
	permissions: [],
	keyboard: 'Each toast has a close button; toasts never take focus.',
	fixtures: [
		{
			id: 'tones',
			label: 'سه نوع اعلان',
			story,
			overlay: true,
			props: {
				triggerLabel: 'نشان دادن اعلان‌ها',
				items: [
					{ text: 'پیوند رونوشت شد.', tone: 'info' },
					{ text: 'تغییرات ذخیره شد.', tone: 'success' },
					{ text: 'ذخیره نشد: اتصال برقرار نیست.', tone: 'danger' }
				]
			}
		}
	]
};
