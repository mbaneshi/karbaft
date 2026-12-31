/**
 * A module's declared read (`GET /v1/reads/{name}`) in a screen document: as
 * one item, the fields of its one value and each of its row lists by name; as
 * records, its one list, for a table. How a field is written is what its schema
 * says, as a record's. The route keeps the right and the module's switch.
 */
import type { Row } from '$lib/api/daftar';
import { modules } from '$lib/api/modules';
import { Problem } from '$lib/api';
import { screenRead } from '$lib/api/reads';
import { views, type ReadInfo, type ViewBind } from '$lib/api/views';
import { faDigits, latinDigits } from '$lib/components/digits';
import { LATIN } from '$lib/i18n';
import { dayInWords } from '$lib/jalali';
import { readOnly, usable } from '$lib/moduleState';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import type { FieldSchema } from '$lib/types';
import type { Item, RecordsSource } from './reads';
import { cellsOf, fieldColumns } from './recordReads';
import { refusalOf } from './screenState.svelte';

export const MODULE_ROUTE = 'GET /v1/reads/{name}';

/** A route's refusal in its own words; anything else is the connection. */
const refused = <T>(p: Promise<T>): Promise<T> =>
	p.catch((e: unknown) => {
		throw refusalOf(e);
	});

const off = () => refusalOf(new Problem({ status: 404, code: 'module.disabled', title: '', detail: '' }));

/**
 * How a page writes a field: a day with its weekday; money in the unit people
 * say (toman), where a record's form keeps rials; a time, and a short number
 * that is a name (a unit's), in the digits of this language. A longer number
 * is a code and stays as it is.
 */
function written(f: FieldSchema, value: unknown, stored: unknown): unknown {
	if (f['x-money'] && typeof stored === 'number') return showAmount(stored, session.currency);
	if (typeof value !== 'string') return value;
	if (f['x-widget'] === 'date') return dayInWords(value) || value;
	if (/^[۰-۹:]+$/.test(value)) return LATIN ? latinDigits(value) : value;
	return /^[0-9]{1,4}$/.test(value) ? faDigits(value) : value;
}

/**
 * One drawing asks for the list of declared reads once, however many blocks.
 * `chosen` is what the person chose on the screen (a building, a month): every
 * read that declares such a filter takes it, unless the document says the
 * filter itself; an empty one there asks for all.
 */
export function moduleReads(chosen: Record<string, string> = {}): { item(bind: ViewBind): Promise<Item>; records(bind: ViewBind): Promise<RecordsSource> } {
	let listed: Promise<ReadInfo[]> | undefined;
	async function declared({ from }: ViewBind): Promise<ReadInfo> {
		// A declared read is `<module>.<name>`; nothing else is worth asking about.
		if (!/^[a-z0-9_]+\.[a-z0-9_.]+$/.test(from)) throw new Error(`no read ${from}`);
		listed ??= refused(views()).then((v) => v?.reads ?? []);
		const known = (await listed).find((r) => r.name === from && r.route === MODULE_ROUTE);
		if (!known) throw new Error(`no read ${from}`);
		return known;
	}
	const whereOf = (read: ReadInfo, bind: ViewBind) => ({
		...Object.fromEntries(Object.entries(chosen).filter(([k]) => read.filters.includes(k))),
		...bind.where
	});
	return {
		async item(bind) {
			const where = whereOf(await declared(bind), bind);
			const answer = await refused(screenRead<Record<string, unknown>>(bind.from, where));
			const item: Item = {};
			for (const [key, part] of Object.entries(answer)) {
				if (Array.isArray(part)) item[key] = part;
				// The one value; absent (null) it gives none of its fields.
				else if (part !== null) Object.assign(item, part);
			}
			return item;
		},
		async records(bind) {
			const home = (await refused(modules())).find((m) => m.id === bind.from.split('.')[0]);
			if (home && !usable(home)) throw off();
			const read = await declared(bind);
			const lists = Object.entries(read.parts ?? {}).filter(([, p]) => p.list);
			if (lists.length !== 1) throw new Error(`${bind.from} is no list`);
			const [key, { schema }] = lists[0];
			const fields = Object.entries(schema.properties ?? {}) as [string, FieldSchema][];
			// What is written out as words here is text to the table.
			const days = fields.filter(([, f]) => f['x-widget'] === 'date').map(([k]) => k);
			const columns = fieldColumns(schema)
				.map((c) => ({ ...c, folded: c.folded || c.key === 'id', kind: days.includes(c.key) ? ('text' as const) : c.kind, whole: days.includes(c.key) || undefined }));
			const toRow = (r: Record<string, unknown>, i: number): Row => {
				const cells = cellsOf({ schema }, r);
				for (const [k, f] of fields) {
					const cell = cells[k];
					if (cell?.state === 'value') cells[k] = { state: 'value', value: written(f, cell.value, r[k]) };
				}
				return { key: String(r.id ?? i), version: null, cells };
			};
			return {
				locked: !!home && readOnly(home),
				// These lists stand where hand-built tables stood, and those break their lines.
				wraps: true,
				named: schema.properties?.name ? 'name' : undefined,
				entity: { label: read.label, labelPlural: read.label, columns, titleColumn: schema.properties?.name ? 'name' : columns[0]?.key, schema, commands: {} },
				// The read answers whole: how many is its own `limit`, and there is no next page.
				load: () => refused(screenRead<Record<string, Record<string, unknown>[]>>(bind.from, whereOf(read, bind))).then((a) => ({ rows: (a[key] ?? []).map(toRow), next: null }))
			};
		}
	};
}
