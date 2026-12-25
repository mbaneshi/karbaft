import type { CatalogEntry } from './catalog';
import Stepper from './Stepper.svelte';

const steps = [
	{ id: 'new', label: 'تازه' },
	{ id: 'confirmed', label: 'تأیید شد' },
	{ id: 'packed', label: 'بسته‌بندی شد' },
	{ id: 'sent', label: 'فرستاده شد' },
	{ id: 'delivered', label: 'تحویل شد' }
];

export const entry: CatalogEntry = {
	id: 'stepper',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'گام‌های وضعیت',
	summary:
		'Where a thing stands on a fixed path of states, every step named. It only shows; the screen owns the buttons that move it. A path that was left (a cancelled order) says so in words and has no current step.',
	component: Stepper,
	props: [
		{ name: 'label', type: 'string', required: true, doc: "The list's accessible name." },
		{ name: 'steps', type: '{ id: string; label: string }[]', required: true, doc: 'The path, in order.' },
		{ name: 'current', type: 'string', doc: 'The id of the step reached; with `stopped`, the last one reached before it.' },
		{ name: 'stopped', type: 'string', doc: 'The words for a path that was left, such as «لغو شد».' }
	],
	variants: ['under way', 'finished', 'stopped'],
	slots: [],
	reads: [
		'--color-text-default',
		'--color-text-muted',
		'--color-text-brand',
		'--color-border-strong',
		'--color-surface-selected',
		'--color-state-success',
		'--color-state-danger',
		'--radius-pill',
		'--space-gap-inline',
		'--space-gap-stack',
		'--font-size-sm'
	],
	phone: 'One step to a line in a container under 28rem; a row of equal columns above it.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'Not focusable: it holds no control.',
	fixtures: [
		{ id: 'under-way', label: 'سفارشی که بسته‌بندی شده', props: { label: 'گام‌های سفارش', steps, current: 'packed' } },
		{ id: 'finished', label: 'تحویل‌شده', props: { label: 'گام‌های سفارش تحویل‌شده', steps, current: 'delivered' } },
		{ id: 'stopped', label: 'لغوشده پس از تأیید', props: { label: 'گام‌های سفارش لغوشده', steps, current: 'confirmed', stopped: 'لغو شد' } }
	]
};
