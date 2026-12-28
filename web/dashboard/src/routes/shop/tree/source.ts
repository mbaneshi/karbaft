/**
 * What `daftar.browse` gives for the products, narrowed for the list: the parts of
 * today's list that no view can say in data yet (docs/operations/ui-engine/product-list.md).
 * Six columns in this order, newest first, category names for ids, the price in words.
 */
import type { Filter, Row } from '$lib/api/daftar';
import type { TableQuery } from '$lib/components/data';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import type { RecordsSource } from '$lib/view/reads';
import { SHOP } from '../messages';

export const COLUMNS = ['data.name', 'data.category', 'data.price_rial', 'data.in_stock', 'data.published', 'updated_at'];
const CATEGORY = 'data.category';
const PRICE = 'data.price_rial';

/** A filter on the category column takes a name: the one category it names becomes its id. */
function byName(f: Filter, names: Record<string, string>): Filter {
	if (f.column !== CATEGORY || typeof f.value !== 'string') return f;
	const typed = f.value;
	const hits = Object.keys(names).filter((id) => (f.op === 'contains' ? names[id].includes(typed) : names[id] === typed));
	return hits.length === 1 ? { column: f.column, op: f.op === 'ne' ? 'ne' : 'eq', value: hits[0] } : f;
}

function cells(row: Row, names: Record<string, string>): Row {
	const out = { ...row.cells };
	const category = out[CATEGORY];
	if (category?.state === 'value') {
		out[CATEGORY] = { state: 'value', value: names[String(category.value)] ?? SHOP.noCategory };
	}
	const price = out[PRICE];
	if (price?.state === 'value' && typeof price.value === 'number') {
		out[PRICE] = { state: 'value', value: price.value > 0 ? showAmount(price.value, session.currency, 'rial') : SHOP.priceCall };
	}
	return { ...row, cells: out };
}

export function productSource(source: RecordsSource, names: Record<string, string>, mayWrite: boolean): RecordsSource {
	const columns = COLUMNS.flatMap((key) => source.entity.columns.filter((c) => c.key === key)).map((c) => ({
		...c,
		// An id sorts by nothing a person reads.
		sortable: c.key === CATEGORY ? false : c.sortable,
		label: c.key === 'updated_at' ? SHOP.colChanged : c.label
	}));
	// «کالای تازه» stays the frame's button, to the shop's own editor, which fills the address and the code.
	const { create: _, ...commands } = source.entity.commands;
	const { load, loadRow } = source;
	return {
		...source,
		entity: { ...source.entity, columns, commands },
		pageSize: 25,
		load: async (q: TableQuery, search) => {
			const page = await load(
				{ ...q, sort: q.sort ?? 'updated_at', desc: q.sort ? q.desc : true, filters: q.filters.map((f) => byName(f, names)) },
				search
			);
			return { ...page, rows: page.rows.map((r) => cells(r, names)) };
		},
		loadRow: loadRow && (async (key) => cells(await loadRow(key), names)),
		loadValue: mayWrite ? source.loadValue : undefined,
		run: mayWrite ? source.run : undefined
	};
}
