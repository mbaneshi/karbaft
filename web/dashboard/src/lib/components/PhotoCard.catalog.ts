import type { CatalogEntry } from './catalog';
import PhotoCard from './PhotoCard.svelte';

/** A small inline picture for the fixtures: the gallery loads nothing from a server. */
const picture = (fill: string, mark: string) =>
	`data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 160 120'><rect width='160' height='120' fill='%23${fill}'/><rect x='58' y='22' width='44' height='76' rx='8' fill='%23${mark}'/></svg>`;

export const entry: CatalogEntry = {
	id: 'photo-card',
	kind: 'component',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'کارت عکس‌دار',
	summary:
		'A card for a thing people know by its picture (a product): the photo, its name, one muted line, one emphasised value and a few status words. With `href` the whole card is one link named by the title. No photo, or one that fails to load, shows a placeholder that says so.',
	component: PhotoCard,
	props: [
		{ name: 'title', type: 'string', required: true, doc: 'The name; the link text when `href` is set.' },
		{ name: 'href', type: 'string', doc: 'Makes the whole card one link.' },
		{ name: 'image', type: 'string | null', doc: "The photo's address on the site's own origin; absent or failing: the placeholder." },
		{ name: 'alt', type: 'string', doc: 'Text for the photo; empty (the default) when the title says it all.' },
		{ name: 'note', type: 'string', doc: 'A muted line under the title (a category, a code).' },
		{ name: 'value', type: 'string', doc: 'The emphasised line, already formatted (a price in rials).' },
		{ name: 'badges', type: "{ text: string; tone?: 'neutral' | 'info' | 'success' | 'warning' | 'danger' }[]", doc: 'Status words, each a Badge; the word carries the meaning, the tone only adds colour.' }
	],
	variants: ['with photo', 'placeholder', 'link', 'plain'],
	slots: [],
	reads: [
		'--color-surface-raised',
		'--color-surface-sunken',
		'--color-border-default',
		'--color-border-strong',
		'--color-text-muted',
		'--color-focus-ring',
		'--size-focus-ring',
		'--radius-card',
		'--space-inset-card',
		'--font-size-sm'
	],
	phone: 'Fills its grid cell (two cards per row at 360 px); the photo keeps 4:3, long names wrap.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: [],
	keyboard: 'With `href`: one tab stop, the title link; the focus ring is drawn around the whole card. Enter follows it.',
	fixtures: [
		{
			id: 'product',
			label: 'کالا با عکس',
			props: {
				title: 'قاب گوشی مشکی',
				href: '#photo-card',
				image: picture('d9e4ec', '22303a'),
				alt: 'قاب مشکی از روبه‌رو',
				note: 'قاب گوشی',
				value: '۱٬۲۵۰٬۰۰۰ ریال',
				badges: [
					{ text: 'موجود', tone: 'success' },
					{ text: 'منتشر شده', tone: 'success' }
				]
			}
		},
		{
			id: 'no-photo',
			label: 'بدون عکس، ناموجود و پیش‌نویس',
			props: {
				title: 'شارژر دیواری بیست وات با کابل یک‌متری',
				href: '#photo-card',
				note: 'شارژر',
				value: '۳٬۴۰۰٬۰۰۰ ریال',
				badges: [{ text: 'ناموجود', tone: 'warning' }, { text: 'پیش‌نویس' }]
			}
		},
		{ id: 'plain', label: 'فقط عکس و نام، بدون پیوند', props: { title: 'محافظ صفحه', image: picture('ece4d9', '8a6d3b') } }
	]
};
