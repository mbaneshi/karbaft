/**
 * `entities.list` and `entities.row`: a screen document names a record type,
 * and its rows come from the routes the record pages use, so the right, the
 * module's switch, the search and the pages are those routes'. Values are as
 * stored, nothing is masked; the assistant is never offered these reads, and
 * a page that reads `daftar.browse`, where a phone is masked, stays with it.
 * `where.q` is the search a list starts with; what the person types replaces it.
 */
import { Problem } from '$lib/api';
import { me } from '$lib/api/auth';
import type { Row } from '$lib/api/daftar';
import { getEntity, listEntities, revisions } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import type { ViewBind } from '$lib/api/views';
import type { HistoryLoader, PatternColumn } from '$lib/components/patterns';
import { allowed } from '$lib/menu';
import { jalaliMonth } from '$lib/jalali';
import { showAmount } from '$lib/money';
import { ENTITIES } from '$lib/messages/entities';
import { UI } from '$lib/messages/ui';
import { readOnly, usable } from '$lib/moduleState';
import { enumOptions, orderedFields } from '$lib/schemaFields';
import { session } from '$lib/session.svelte';
import type { EntityInfo, EntityRow, FieldSchema } from '$lib/types';
import { refusalOf } from './screenState.svelte';
import { commandRunner } from '../../routes/daftar/describe';
import { excerpt } from '../../routes/shop/logic';
import type { RecordsSource } from './reads';

export const RECORD_READS = ['entities.list', 'entities.row'];

const refused = <T>(p: Promise<T>): Promise<T> =>
	p.catch((e: unknown) => {
		throw refusalOf(e);
	});

function kindOf(f: FieldSchema): PatternColumn['kind'] {
	const types = [f.type ?? 'string'].flat();
	if (f['x-money']) return 'money-form';
	// A yes/no is written out as words (`shownOf`).
	if (f.enum || f['x-ref'] || (types.includes('boolean') && f['x-labels'])) return 'text';
	if (types.includes('integer')) return 'integer';
	if (types.includes('number')) return 'real';
	if (types.includes('boolean')) return 'boolean';
	// A list is written as how many it holds.
	if (types.includes('array')) return 'integer';
	if (types.includes('object') || f.$ref) return 'json';
	return f['x-widget'] === 'date' || f['x-widget'] === 'datetime' ? 'datetime' : 'text';
}

/** A number to call, and what is too long for a cell: a list does not lay these open for everyone who passes the screen. */
function foldedOf(f: FieldSchema): boolean {
	return f['x-type'] === 'phone' || kindOf(f) === 'json' || [f.type].flat().includes('array') || ['textarea', 'markdown'].includes(f['x-widget'] ?? '');
}

/** The record's fields in the order of its form, then its last change: the one column the route sorts by. It filters by none. */
export const fieldColumns = (schema: EntityInfo['schema']): PatternColumn[] =>
	orderedFields(schema).map(([key, f]) => ({ key, label: f['x-label'] ?? key, kind: kindOf(f), sortable: false, filterable: false, folded: foldedOf(f) }));

function columnsOf(info: EntityInfo): PatternColumn[] {
	const fields = fieldColumns(info.schema);
	return [...fields, { key: 'updated_at', label: ENTITIES.colUpdated, kind: 'datetime', sortable: true, filterable: false }];
}

/** A list or a nested value in full, each entry by its fields' labels. */
function inFull(f: FieldSchema | undefined, value: unknown, root: unknown): string {
	const ref = f?.$ref?.split('/').pop();
	const s = (ref ? (root as { $defs?: Record<string, FieldSchema> }).$defs?.[ref] : f) as (FieldSchema & { properties?: Record<string, FieldSchema> }) | undefined;
	if (Array.isArray(value)) return value.map((v) => inFull(s?.items, v, root)).join('؛ ');
	if (typeof value !== 'object' || value === null) return String(shownOf(s ?? {}, value) ?? '');
	return Object.entries(value)
		.filter(([, v]) => v !== null && v !== '' && !(Array.isArray(v) && !v.length))
		.map(([k, v]) => `${s?.properties?.[k]?.['x-label'] ?? k}: ${inFull(s?.properties?.[k], v, root)}`)
		.join('، ');
}

/** A stored value as a list writes it, by what its field's schema says. */
export function shownOf(f: FieldSchema, value: unknown, titles?: Record<string, string>): unknown {
	if (value === null || value === undefined) return null;
	if (Array.isArray(value)) return value.length;
	if (f.enum) return enumOptions(f, String(value)).find((o) => o.value === String(value))?.label ?? value;
	if (f['x-ref'] && titles && typeof value === 'string') return titles[value] ?? UI.refRemoved;
	// In rials, as the record's own form takes it.
	if (f['x-money'] && typeof value === 'number') return showAmount(value, session.currency, 'rial');
	if (f['x-month'] && typeof value === 'string') return jalaliMonth(value);
	// A yes/no in the schema's own two words, yes first; without them the table says yes or no.
	if (typeof value === 'boolean') return f['x-labels']?.[value ? 0 : 1] ?? value;
	return value;
}

/**
 * A stored row as the table's cells: a choice by its label, a related record
 * by its title. A field the row lacks shows its default now; in the history
 * (`then`) it stays empty, for nobody had said it that day.
 */
export function cellsOf(info: Pick<EntityInfo, 'schema'>, data: Record<string, unknown>, titles?: Record<string, string>, then = false): Row['cells'] {
	const cells: Row['cells'] = {};
	for (const [key, f] of orderedFields(info.schema)) {
		const stored = data[key] ?? (then ? null : (f.default ?? null));
		// A list shows the start of a long text; its history keeps the whole.
		const long = !then && f['x-widget'] === 'textarea' && typeof stored === 'string' && stored !== '';
		// History says a list in full: a count would hide that an entry changed.
		const value = f['x-money'] && typeof stored === 'number' ? stored : long ? excerpt(stored as string) : then && Array.isArray(stored) ? inFull(f, stored, info.schema) : shownOf(f, stored === '' ? null : stored, titles);
		cells[key] = { state: 'value', value };
	}
	return cells;
}

/** What `bind` reads. A type of a module that is off or absent is refused as its route refuses it. */
export async function recordsOf(bind: ViewBind): Promise<RecordsSource> {
	const w = bind.where ?? {};
	const type = String(w.type ?? '');
	const key = typeof w.key === 'string' && w.key ? w.key : undefined;
	const fixed = typeof w.q === 'string' ? w.q : '';
	const [mods, person] = await refused(Promise.all([modules(), me()]));
	const home = mods.find((m) => usable(m) && m.entities.some((e) => e.type === type));
	const info = home?.entities.find((e) => e.type === type);
	if (!home || !info) {
		// A switched-off module is known here: no route is asked.
		const held = mods.find((m) => !usable(m) && m.entities.some((e) => e.type === type));
		if (held) throw refusalOf(new Problem({ status: 404, code: 'module.disabled', title: '', detail: '' }));
		// The route says why: no such type, no right, or the module is off.
		await refused(listEntities(type, { limit: 1 }));
		throw new Error(`no record type ${type}`);
	}
	const known = info;
	const writes = !readOnly(home) && allowed(person.perms, `${type}:write`);
	const toRow = (r: EntityRow, titles?: Record<string, string>): Row => ({
		key: r.id,
		version: r.version,
		cells: { ...cellsOf(known, r.data, titles), updated_at: { state: 'value', value: r.updated_at ?? null } }
	});
	const loadHistory: HistoryLoader = (id) =>
		refused(revisions(type, id)).then((items) =>
			items.map((r) => ({
				version: r.version,
				at: r.at,
				actor: r.actor_name ?? r.actor,
				event: r.event as 'created' | 'updated' | 'deleted',
				event_seq: null,
				cells: cellsOf(known, r.data, undefined, true)
			}))
		);
	const loader =
		(only: { by?: string; is?: string[] } = {}): RecordsSource['load'] =>
		(q, search) =>
			refused(
				listEntities(type, {
					q: search || fixed || undefined,
					after: q.after,
					limit: q.limit,
					...only,
					...(q.sort === 'updated_at' ? { sort: 'updated_at' as const, desc: !!q.desc } : {})
				})
			).then((p) => ({ rows: p.items.map((r) => toRow(r, p.ref_titles ?? {})), next: p.next }));
	const source: RecordsSource = {
		searches: 'names',
		locked: readOnly(home),
		entity: {
			label: known.label,
			labelPlural: known.label_plural,
			columns: columnsOf(known),
			titleColumn: known.title_field,
			schema: known.schema,
			commands: writes ? { create: `${type}.create`, update: `${type}.update`, delete: `${type}.delete` } : {}
		},
		load: loader(),
		narrow: (field) => {
			const f = known.schema.properties?.[field];
			const yesNo = f && [f.type ?? []].flat().includes('boolean') && f['x-labels'];
			if (!f || !(f.enum || yesNo)) return undefined;
			const options = f.enum ? enumOptions(f) : [true, false].map((v, i) => ({ value: String(v), label: f['x-labels']![i] }));
			return { field, label: f['x-label'] ?? field, options, load: (value) => loader({ by: field, is: [value] }) };
		},
		loadHistory,
		loadValue: writes ? (row) => refused(getEntity(type, row.key)).then((e) => ({ id: e.id, version: e.version, value: e.data })) : undefined,
		run: writes ? commandRunner : undefined
	};
	// A key that was asked for and is empty must not open a form for a new record.
	if (bind.from === 'entities.row' && 'key' in w && !key) throw new Error(`no ${type} without its key`);
	if (bind.from === 'entities.row' && key) {
		const e = await refused(getEntity(type, key));
		const title = e.data[known.title_field];
		source.row = { id: e.id, version: e.version, value: e.data, title: title === undefined ? undefined : String(title) };
	}
	return source;
}
