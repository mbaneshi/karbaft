import type { CatalogEntry } from '../catalog';
import ScreenGuide from './ScreenGuide.svelte';

export const entry: CatalogEntry = {
	id: 'screen-guide',
	kind: 'pattern',
	surface: 'dashboard',
	version: '2.0.0',
	title: 'راهنمای صفحه',
	summary:
		"What a screen is for: one sentence on why, one example and three steps. It starts as one line that opens on a press; «فهمیدم» takes it away for that address (this browser's storage). `PageHeader` draws it from `lib/messages/guides.ts`; screens pass nothing.",
	component: ScreenGuide,
	props: [
		{ name: 'path', type: 'string', required: true, doc: 'The dashboard address the choice to close is remembered for.' },
		{ name: 'text', type: 'ScreenGuideText', required: true, doc: '{ why, example, steps: [3] } in Persian.' },
		{ name: 'shown', type: 'string', doc: 'The line the page header already shows; when `text.why` is the same sentence it is not printed a second time.' },
		{ name: 'folded', type: 'boolean', doc: 'Default true: one line with the button that opens it, without remembering anything. False: open from the start.' }
	],
	variants: ['open', 'closed'],
	slots: [],
	reads: ['--space-inset-card', '--space-gap-stack', '--space-gap-inline', '--space-gap-section', '--radius-card', '--color-surface-raised', '--color-border-default', '--color-text-muted'],
	phone: 'One column; the three steps wrap under each other.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	fixtures: [{ id: 'open', label: 'راهنمای باز', props: { path: '/dev-kit/sample', folded: false, text: { why: 'کسانی که از سایت درخواست فرستاده‌اند.', example: 'مریمی شماره گذاشته است.', steps: ['درخواست را باز کنید', 'تماس بگیرید', 'وضعیت را ثبت کنید'] } } }]
};
