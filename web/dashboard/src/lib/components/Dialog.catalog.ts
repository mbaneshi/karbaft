import type { CatalogEntry } from './catalog';
import Dialog from './Dialog.svelte';
import story from './Dialog.story.svelte';

export const entry: CatalogEntry = {
	id: 'dialog',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پنجرهٔ گفت‌وگو',
	summary: 'A modal dialog (Bits UI): focus is trapped inside, Escape and the close button close it, focus returns to the trigger. `actions` sits at the bottom.',
	component: Dialog,
	props: [
		{ name: 'open', type: 'boolean', doc: 'Bindable; closed by default.' },
		{ name: 'title', type: 'string', required: true, doc: 'The heading and the accessible name.' },
		{ name: 'description', type: 'string', doc: 'One line under the title, its accessible description.' },
		{ name: 'trigger', type: 'Snippet<[Record<string, unknown>]>', doc: 'Optional trigger; spread the props it receives on your button.' }
	],
	variants: ['confirm', 'plain'],
	slots: ['trigger(props)', 'children', 'actions'],
	reads: ['--color-overlay-scrim', '--color-surface-raised', '--color-border-default', '--shadow-overlay', '--radius-card', '--space-inset-card', '--z-overlay'],
	phone: 'Centred, at most the screen width less 2 rem; the body scrolls when it is taller than the screen.',
	motion: { none: 'Appears and disappears at once.', full: 'Appears and disappears at once.' },
	permissions: [],
	keyboard: 'Enter or Space on the trigger opens it; Tab stays inside; Escape closes and focus returns to the trigger.',
	fixtures: [
		{
			id: 'confirm',
			label: 'تأیید حذف',
			story,
			overlay: true,
			props: {
				triggerLabel: 'حذف مشتری',
				title: 'این مشتری حذف شود؟',
				description: 'نوبت‌ها و یادداشت‌های او هم پاک می‌شوند.',
				body: 'این کار برگشت ندارد.',
				cancel: 'انصراف',
				confirm: 'حذف',
				danger: true
			}
		},
		{
			id: 'plain',
			label: 'فقط متن',
			story,
			overlay: true,
			props: {
				triggerLabel: 'دربارهٔ این صفحه',
				title: 'دربارهٔ این صفحه',
				body: 'هر نوبت تازه اینجا دیده می‌شود. برای جابه‌جایی، روی نوبت بزنید.'
			}
		}
	]
};
