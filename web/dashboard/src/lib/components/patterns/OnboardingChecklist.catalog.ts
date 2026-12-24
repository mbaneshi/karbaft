import type { CatalogEntry } from '../catalog';
import OnboardingChecklist from './OnboardingChecklist.svelte';
import type { OnboardingStep, StepKey } from '$lib/api/onboarding';

const ORDER: [StepKey, string][] = [
	['name', '/settings/site'],
	['contact', '/e/page/p1'],
	['logo', '/settings/site'],
	['privacy', '/e/page/p2'],
	['bale', '/settings/notify'],
	['first_post', '/e/post/new']
];
const steps = (done: StepKey[], review: StepKey[] = []): OnboardingStep[] =>
	ORDER.map(([key, href]) => ({ key, done: done.includes(key), review: review.includes(key), href, skippable: key === 'first_post' }));

export const entry: CatalogEntry = {
	id: 'onboarding-checklist',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'فهرست شروع کار',
	summary:
		"The owner's first-run checklist: a titled card with progress, one row per step (a tick or an empty ring, the step in words, «انجام» as a link to the dashboard page that does it, «لازم ندارم» for a skippable step), «بعداً» to hide it for the session. When every step is closed it says so once, then draws nothing. The page fetches the steps; the card only draws and remembers (skips, the finished line and «بعداً» live in this browser's storage).",
	component: OnboardingChecklist,
	props: [
		{ name: 'remember', type: 'boolean', doc: 'Default true. False: read and write no browser storage (the gallery).' },
		{ name: 'steps', type: 'OnboardingStep[]', required: true, doc: '{ key, done, review, href, skippable } in the server order (GET /v1/onboarding); href has no /admin base. review: a pack\'s sample (#365), shown with a «نمونه» badge and «همین بماند».' },
		{ name: 'onconfirm', type: '(key) => Promise<void>', doc: 'Keeps a review step as it is (POST /v1/onboarding/confirm/{key}); without it only the edit link shows.' }
	],
	variants: ['open list', 'finished line'],
	slots: [],
	reads: [
		'--space-inset-card',
		'--space-gap-stack',
		'--space-gap-section',
		'--space-gap-inline',
		'--radius-card',
		'--radius-control',
		'--color-surface-raised',
		'--color-border-default',
		'--color-border-strong',
		'--color-surface-hover',
		'--color-focus-ring',
		'--size-focus-ring',
		'--font-size-lg',
		'--font-size-sm',
		'--color-state-success',
		'--color-state-danger',
		'--color-text-muted',
		'--color-text-brand',
		'--size-touch'
	],
	data: {
		shape: 'records',
		fields: 'steps: { key: name | contact | logo | privacy | bale | first_post | sample_text | booking_hours | delivery, done, review, href, skippable, places? }[]',
		source: 'onboarding.Onboarding'
	},
	phone: 'One column: the step text takes the row and its buttons wrap under it; every control keeps the touch size.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: ['site:status'],
	keyboard: 'Tab visits «بعداً», then each open step\'s link and skip button in reading order; Enter follows a link or presses a button.',
	fixtures: [
		{ id: 'all-open', label: 'هیچ گامی انجام نشده', props: { remember: false, steps: steps([]) } },
		{ id: 'some-done', label: 'دو گام انجام شده', props: { remember: false, steps: steps(['name', 'logo']) } },
		{ id: 'finished', label: 'همه انجام شده', props: { remember: false, steps: steps(ORDER.map(([k]) => k)) } }
	]
};
