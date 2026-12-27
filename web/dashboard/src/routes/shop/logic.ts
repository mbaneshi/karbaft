/** The shop screens' pure logic: what a product's card shows, and the client-side category filter. */
import { mediaUrl } from '$lib/api/storage';
import type { Row } from '$lib/api/daftar';
import { faDigits, latinDigits } from '$lib/components/digits';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import type { EntityRow, FieldSchema } from '$lib/types';
import { ENTITIES } from '$lib/messages/entities';
import { ORDERS, SHOP } from './messages';

type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

export interface ProductCard {
	id: string;
	title: string;
	image: string | null;
	alt: string;
	note: string;
	value: string;
	badges: { text: string; tone?: Tone }[];
}

/** The width asked of `/media/{id}`: enough for a card on a dense phone screen. */
export const CARD_PHOTO_WIDTH = 480;

/** A product's first photo that names a stored file: the one its card shows. */
export function firstPhoto(data: Record<string, unknown>): { image: string; alt: string } | null {
	const photos = Array.isArray(data.photos) ? data.photos : [];
	for (const p of photos) {
		if (p && typeof p === 'object' && typeof (p as { image?: unknown }).image === 'string' && (p as { image: string }).image !== '') {
			const alt = (p as { alt?: unknown }).alt;
			return { image: (p as { image: string }).image, alt: typeof alt === 'string' ? alt : '' };
		}
	}
	return null;
}

/** What the card of one product shows; `categories` is `{id: name}` from the list response. */
export function productCard(row: EntityRow, categories: Record<string, string>): ProductCard {
	const d = row.data;
	const photo = firstPhoto(d);
	const name = typeof d.name === 'string' && d.name !== '' ? d.name : row.id;
	const category = typeof d.category === 'string' ? categories[d.category] : undefined;
	return {
		id: row.id,
		title: name,
		image: photo ? mediaUrl(photo.image, CARD_PHOTO_WIDTH) : null,
		alt: photo?.alt ?? '',
		note: category ?? SHOP.noCategory,
		// Minor units of the site's currency: rial through the kit's one rial format, as it always was.
		// Zero means no fixed price: the public page says the same words (shop.call), not "0 rial".
		value: typeof d.price_rial === 'number' ? (d.price_rial > 0 ? showAmount(d.price_rial, session.currency, 'rial') : SHOP.priceCall) : '',
		badges: [
			d.in_stock === true ? { text: SHOP.inStock, tone: 'success' } : { text: SHOP.outOfStock, tone: 'warning' },
			d.published === true ? { text: ENTITIES.published, tone: 'success' } : { text: ENTITIES.draft }
		]
	};
}

/** The products of one category; every product when none is chosen. */
export function inCategory(rows: EntityRow[], category: string): EntityRow[] {
	return category === '' ? rows : rows.filter((r) => r.data.category === category);
}

/** «۳ کالا», or «۳ از ۱۲ کالا» while a category narrows the list. */
export function countLine(shown: number, all: number): string {
	return shown === all ? SHOP.count(faDigits(shown)) : SHOP.countOf(faDigits(shown), faDigits(all));
}

/** The Persian label of an enum value, from the field's own schema (`x-labels`); the value itself when it has none. */
export function enumLabel(field: FieldSchema | undefined, value: unknown): string {
	if (typeof value !== 'string') return '';
	const i = field?.enum?.indexOf(value) ?? -1;
	return (field?.['x-labels'] as string[] | undefined)?.[i] ?? value;
}

const text = (v: unknown) => (typeof v === 'string' ? v : '');

/** One line of a longer text for a table cell; the full text is in the opened request. */
export function excerpt(s: string, max = 80): string {
	const one = s.split(/\s+/).filter(Boolean).join(' ');
	return one.length > max ? `${one.slice(0, max).trimEnd()}…` : one;
}

/** A purchase request as a table row: who, for which product, the message, its status and when it last changed. */
export function requestRow(r: EntityRow, products: Record<string, string>, status: FieldSchema | undefined, removed: string): Row {
	const product = text(r.data.product);
	return {
		key: r.id,
		version: r.version,
		cells: {
			name: { state: 'value', value: text(r.data.name) || r.id },
			product: { state: 'value', value: product ? (products[product] ?? removed) : null },
			message: { state: 'value', value: excerpt(text(r.data.message)) || null },
			status: { state: 'value', value: enumLabel(status, r.data.status ?? 'new') },
			updated_at: { state: 'value', value: r.updated_at ?? null }
		}
	};
}

/** A category as a table row: its name, how many attributes describe its products, published or not, last change. */
export function categoryRow(r: EntityRow): Row {
	const n = Array.isArray(r.data.attributes) ? r.data.attributes.length : 0;
	return {
		key: r.id,
		version: r.version,
		cells: {
			name: { state: 'value', value: text(r.data.name) || r.id },
			attributes: { state: 'value', value: n ? SHOP.attributes(faDigits(n)) : SHOP.noAttributes },
			status: { state: 'value', value: r.data.published === true ? ENTITIES.published : ENTITIES.draft },
			updated_at: { state: 'value', value: r.updated_at ?? null }
		}
	};
}

/** A delivery method as a table row: its name, price in rials as its form takes it, place and whether it is offered. */
export function methodRow(r: EntityRow): Row {
	return {
		key: r.id,
		version: r.version,
		cells: {
			name: { state: 'value', value: text(r.data.name) || r.id },
			price: { state: 'value', value: typeof r.data.price_rial === 'number' ? showAmount(r.data.price_rial, session.currency, 'rial') : null },
			position: { state: 'value', value: typeof r.data.position === 'number' ? r.data.position : null },
			status: { state: 'value', value: r.data.active === true ? ORDERS.active : ORDERS.inactive }
		}
	};
}

/** Why a buyer does not see a record as these values stand; empty when they do. */
export function hiddenBy(type: string, data: Record<string, unknown>, publishedCategories: Set<string> | null): ('unpublished' | 'inactive' | 'category')[] {
	if (type === 'shop_delivery_method') return data.active === true ? [] : ['inactive'];
	const why: ('unpublished' | 'category')[] = data.published === true ? [] : ['unpublished'];
	const category = text(data.category);
	if (type === 'shop_product' && category && publishedCategories && !publishedCategories.has(category)) why.push('category');
	return why;
}

/** The first of `base`, `base-2`, … not yet used; with no base, `prefix-1`, `prefix-2`, …. */
export function freeName(base: string, prefix: string, used: Set<string>): string {
	if (base && !used.has(base)) return base;
	const stem = base || prefix;
	for (let n = base ? 2 : 1; ; n++) if (!used.has(`${stem}-${n}`)) return `${stem}-${n}`;
}

/** An address from a name: its Latin letters and digits; empty for a name with none. */
export function slugOf(name: unknown): string {
	const s = latinDigits(text(name))
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 50)
		.replace(/-+$/, '');
	return /[a-z]/.test(s) ? s : '';
}
