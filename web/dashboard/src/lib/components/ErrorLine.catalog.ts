import type { CatalogEntry } from './catalog';
import ErrorLine from './ErrorLine.svelte';

export const entry: CatalogEntry = {
	id: 'error-line',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'خط خطا',
	summary: 'What went wrong, in one line where the person was working: under a form after a failed save, or in place of a short list. For a screen that could not load, use the error panel.',
	component: ErrorLine,
	props: [
		{ name: 'message', type: 'string | null', doc: 'What happened, from the PROBLEMS table. Without it nothing is drawn, so the caller needs no condition.' },
		{ name: 'id', type: 'string', doc: "For the field's aria-describedby." },
		{ name: 'onretry', type: '() => void | Promise<void>', doc: 'Shows a quiet retry button, busy while it runs.' }
	],
	variants: ['plain', 'with retry'],
	slots: [],
	reads: ['--color-state-danger', '--space-gap-inline'],
	phone: 'Text wraps; the retry button goes under it.',
	motion: { none: 'Static.', full: 'Spinner on the retry button while busy.' },
	permissions: [],
	fixtures: [
		{ id: 'plain', label: 'زیر فرم', props: { message: 'ذخیره نشد. ارتباط با سرور برقرار نشد.' } },
		{ id: 'retry', label: 'با تلاش دوباره', props: { message: 'فهرست باز نشد.', onretry: () => {} } }
	]
};
