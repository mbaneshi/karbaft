import type { CatalogEntry } from './catalog';
import Tooltip from './Tooltip.svelte';
import story from './Tooltip.story.svelte';

export const entry: CatalogEntry = {
	id: 'tooltip',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'راهنمای کوتاه',
	summary: 'A short hint on hover and keyboard focus (Bits UI). Never the only place for information: touch users may not see it.',
	component: Tooltip,
	props: [
		{ name: 'text', type: 'string', required: true, doc: 'The hint; becomes the trigger’s accessible description while shown.' },
		{ name: 'side', type: "'top' | 'right' | 'bottom' | 'left'", doc: 'Default `top`; flips when there is no room.' }
	],
	variants: ['top', 'bottom'],
	slots: ['children(props)'],
	reads: ['--color-surface-inverse', '--color-text-on-inverse', '--radius-control', '--shadow-overlay', '--font-size-sm', '--z-toast'],
	phone: 'Touch never opens it; the trigger must make sense without it.',
	motion: { none: 'Appears at once.', full: 'Appears at once, after a 300 ms hover delay; focus shows it without delay.' },
	permissions: [],
	keyboard: 'Focus on the trigger shows it; Escape or moving focus hides it.',
	fixtures: [
		{
			id: 'top',
			label: 'بالای دکمه',
			story,
			overlay: true,
			opensOn: 'focus',
			props: { text: 'پیوند را برای مشتری بفرستید', triggerLabel: 'رونوشت پیوند', icon: 'copy' }
		},
		{
			id: 'bottom',
			label: 'زیر دکمه',
			story,
			overlay: true,
			opensOn: 'focus',
			props: { text: 'آخرین بار دیروز ذخیره شد', side: 'bottom', triggerLabel: 'تاریخچه' }
		}
	]
};
