import type { CatalogEntry } from './catalog';
import ErrorPanel from './ErrorPanel.svelte';

export const entry: CatalogEntry = {
	id: 'error-panel',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پنل خطا',
	summary: 'A failure the person can act on: what happened, in Persian, and a retry when one makes sense. Announced as an alert.',
	component: ErrorPanel,
	props: [
		{ name: 'title', type: 'string', doc: 'Defaults to «مشکلی پیش آمد».' },
		{ name: 'message', type: 'string', required: true, doc: 'What happened, in Persian (from the PROBLEMS table).' },
		{ name: 'onretry', type: '() => void | Promise<void>', doc: 'Shows a retry button, busy while it runs.' }
	],
	variants: ['plain', 'with retry'],
	slots: [],
	reads: ['--color-state-danger', '--color-border-strong', '--color-surface-raised', '--radius-card'],
	phone: 'Text wraps; the retry button stays under the message.',
	motion: { none: 'Static.', full: 'Spinner on the retry button while busy.' },
	permissions: [],
	fixtures: [
		{ id: 'retry', label: 'با تلاش دوباره', props: { message: 'ارتباط با سرور برقرار نشد.', onretry: () => {} } },
		{ id: 'plain', label: 'بدون تلاش دوباره', props: { title: 'دسترسی ندارید', message: 'این صفحه فقط برای مدیر سایت است.' } }
	]
};
