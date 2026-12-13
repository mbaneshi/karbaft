import type { CatalogEntry } from '../catalog';
import Lesson from './Lesson.svelte';
import { PLAIN, WITH_MEDIA, resolvePicture } from './Lesson.fixtures';

export const entry: CatalogEntry = {
	id: 'lesson',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'درس',
	summary:
		'One plain-language lesson for the site owner: the question, a one-sentence answer, an everyday comparison, 3-5 steps, "your part" and "our part", 2-4 words, then optional media and an optional link to the real screen. Nothing is drawn for media or a screen that is absent. A video does not play by itself under reduced motion.',
	component: Lesson,
	props: [
		{ name: 'resolveMedia', type: '(name: string) => string | undefined', doc: 'Turns a media file name into a URL; defaults to the lessons/media folder. A name that resolves to nothing draws no media.' },
		{ name: 'host', type: 'string', doc: 'The address the dashboard is served from. Only the domain lesson uses it: one line after the answer shows it as the site\'s current address.' },
		{ name: 'lesson', type: 'Lesson', required: true, doc: 'A lesson from $lib/lessons (shape fixed by lessonProblems).' }
	],
	variants: ['plain', 'with media', 'with screen link'],
	slots: [],
	reads: ['--space-gap-stack', '--font-size-xl', '--font-size-lg', '--color-text-brand', '--color-text-muted'],
	phone: 'One column: the two lists stack under 32rem; long lines wrap, nothing scrolls sideways; images and video shrink to the width.',
	motion: { none: 'A video shows its first frame with controls and does not play.', full: 'A video plays muted and loops.' },
	permissions: [],
	keyboard: 'Nothing of its own: the screen link and the video controls are ordinary tab stops.',
	fixtures: [
		{ id: 'plain', label: 'بدون تصویر و پیوند', props: { lesson: { ...PLAIN, screen: undefined } } },
		{ id: 'with-screen', label: 'با پیوند به صفحه، بدون تصویر', props: { lesson: PLAIN } },
		{ id: 'with-media', label: 'با تصویر و پیوند', props: { lesson: WITH_MEDIA, resolveMedia: resolvePicture } }
	]
};
