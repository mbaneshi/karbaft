import type { CatalogEntry } from '../catalog';
import LessonLinks from './LessonLinks.svelte';

export const entry: CatalogEntry = {
	id: 'lesson-links',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'پیوند به درس‌ها',
	summary:
		'Links from a screen to the plain-language lessons that explain it. One lesson draws «این چیست؟»; several draw a muted «راهنما:» and one link per lesson labelled with its short name. An empty list draws nothing.',
	component: LessonLinks,
	props: [{ name: 'ids', type: 'LessonId[]', required: true, doc: 'Lesson ids from $lib/lessons (website, domain, payment, sms, ai, ladder, bands, blocks, history, moduleBlocks); unknown ids are skipped.' }],
	variants: ['one lesson', 'several lessons'],
	slots: [],
	reads: ['--space-gap-inline', '--color-text-brand', '--color-text-muted', '--color-focus-ring', '--size-focus-ring', '--size-touch'],
	phone: 'Links wrap onto further lines; each keeps the touch height.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'Each link is an ordinary tab stop; Enter follows it.',
	fixtures: [
		{ id: 'one', label: 'یک درس', props: { ids: ['payment'] } },
		{ id: 'several', label: 'چند درس', props: { ids: ['website', 'domain'] } }
	]
};
