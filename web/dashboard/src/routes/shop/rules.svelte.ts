import { goto } from '$app/navigation';
import { base } from '$app/paths';
import { createEntity } from '$lib/api/entities';
import { toasts } from '$lib/components';
import { ENTITIES } from '$lib/messages/entities';
import type { EntityInfo, EntityRow } from '$lib/types';
import { listUpTo } from './data';
import { freeName, hiddenBy, slugOf } from './logic';
import { SHOP } from './messages';

/** Where one record of a type opens: the types a buyer can be shown. */
export const RECORDS: Record<string, string> = { shop_product: '/shop/products', shop_category: '/shop/categories', shop_delivery_method: '/shop/delivery' };

/** What the shop adds to one of its records' forms. */
export class ShopRules {
	/** Null until read, or when this person may not read categories. */
	categories = $state<EntityRow[] | null>(null);

	constructor(private type: () => string) {}

	published = () => this.categories && new Set(this.categories.filter((c) => c.data.published === true).map((c) => c.id));

	/** The fields an owner may leave empty say so. */
	worded = (found: EntityInfo): EntityInfo => {
		const hints: Record<string, string> = { slug: SHOP.slugHint, code: SHOP.codeHint, category: SHOP.categoryHint };
		const properties = Object.fromEntries(
			Object.entries(found.schema.properties ?? {}).map(([name, f]) => [name, hints[name] ? { ...f, 'x-hint': hints[name] } : f])
		);
		return { ...found, schema: { ...found.schema, properties } };
	};

	loadCategories = async () => {
		try {
			this.categories = (await listUpTo('shop_category')).items;
		} catch {
			this.categories = null;
		}
	};

	/** The category for a product whose owner chose none; made, published, the first time. */
	private async otherCategory(): Promise<string> {
		const found = (await listUpTo('shop_category')).items.find((r) => r.data.slug === 'other' || r.data.name === SHOP.otherCategory);
		if (found) return found.id;
		const made = await createEntity('shop_category', { name: SHOP.otherCategory, slug: 'other', position: 0, attributes: [], published: true });
		return String(made.id);
	}

	/** An address, a code and a category are made for who leaves them empty; one that exists stays. */
	prepare = async (data: Record<string, unknown>, stored?: Record<string, unknown>) => {
		const type = this.type();
		if (type !== 'shop_product' && type !== 'shop_category') return data;
		const out = { ...data };
		const product = type === 'shop_product';
		const rows = !out.slug || (product && !out.code) ? (await listUpTo(type)).items : [];
		const used = (field: string) => new Set(rows.map((r) => String(r.data[field] ?? '')));
		out.slug ||= stored?.slug || freeName(slugOf(out.name), product ? 'p' : 'c', used('slug'));
		if (product) {
			out.code ||= stored?.code || freeName('', 'K', used('code'));
			if (!out.category && out.name) {
				out.category = await this.otherCategory();
				await this.loadCategories();
			}
		}
		return out;
	};

	/** After a new row: one a buyer cannot see yet stays open, with the reason and the switch. */
	created = (row: { id: string; data: Record<string, unknown> }, list: string, go: (path: string) => unknown = goto) => {
		const type = this.type();
		const unseen = type in RECORDS && hiddenBy(type, row.data, this.published()).length > 0;
		toasts.show(unseen ? SHOP.seen.savedHidden : ENTITIES.created, unseen ? 'info' : 'success');
		void go(unseen ? `${base}${RECORDS[type]}/${encodeURIComponent(row.id)}` : `${base}${list}`);
	};
}
