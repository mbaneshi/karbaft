/**
 * A table's columns with their kinds (kinds.ts), and the titles of the rows a
 * reference column points at, read from the referenced type's own list.
 */
import { listEntities } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import { session } from '$lib/session.svelte';
import type { EntityDescription } from '../patterns/types';
import { showOf } from './kinds';

/** At most this many pages of 200 rows are read for one column; a title past them shows as its id. */
const PAGES = 5;

async function titlesOf(type: string): Promise<Record<string, string>> {
	const info = (await modules()).flatMap((m) => m.entities).find((e) => e.type === type);
	const out: Record<string, string> = {};
	let after: string | undefined;
	for (let page = 0; info && page < PAGES; page++) {
		const res = await listEntities(type, { after, limit: 200 });
		for (const r of res.items) out[r.id] = String(r.data[info.title_field] ?? r.id);
		if (!res.next) break;
		after = res.next;
	}
	return out;
}

/** The columns as they are while `on` is false: a list asks for kinds by naming its layout. */
export function kindColumns(
	entity: () => EntityDescription,
	on: () => boolean,
	zeroWords: () => Record<string, string> | undefined = () => undefined
): { readonly columns: EntityDescription['columns'] } {
	let titles = $state<Record<string, Record<string, string>>>({});
	const shaped = $derived.by(() => {
		const e = entity();
		if (!on()) return e.columns;
		return e.columns.map((c) => {
			const field = c.key.startsWith('data.') ? e.schema.properties?.[c.key.slice(5)] : undefined;
			const show = c.mask && c.mask !== 'visible' ? undefined : showOf(field, e.schema, session.currency, e.words);
			const zero = e.words?.[zeroWords()?.[c.key] ?? ''];
			if (show?.as === 'money' && zero) return { ...c, show: { ...show, zero } };
			// A picture or an id sorts by nothing a person reads.
			return show ? { ...c, show, sortable: show.as === 'image' || show.as === 'reference' ? false : c.sortable } : c;
		});
	});
	const wanted = $derived([...new Set(shaped.flatMap((c) => (c.show?.as === 'reference' ? [c.show.type] : [])))].join(' '));
	$effect(() => {
		for (const type of wanted ? wanted.split(' ') : []) {
			// A type the person may not read has no titles, and its ids are not shown.
			titlesOf(type).then(
				(t) => (titles = { ...titles, [type]: t }),
				() => (titles = { ...titles, [type]: {} })
			);
		}
	});
	const columns = $derived(
		shaped.map((c) => (c.show?.as === 'reference' ? { ...c, show: { ...c.show, titles: titles[c.show.type] } } : c))
	);
	return {
		get columns() {
			return columns;
		}
	};
}
