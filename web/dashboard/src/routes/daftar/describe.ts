/**
 * Daftar's adapter to the catalog patterns: a catalogue `Table` becomes an
 * `EntityDescription`, and the Daftar API becomes the patterns' loaders.
 * This is the only Daftar-specific code the patterns see.
 */
import { base } from '$app/paths';
import {
	browse,
	getRow,
	reveal,
	rowHistory,
	type ForeignKey,
	type Table
} from '$lib/api/daftar';
import { getEntity } from '$lib/api/entities';
import { tableTitle } from '$lib/messages/daftar';
import { ltrText } from '$lib/components/bidi';
import { runCommand } from '$lib/api/commands';
// By file: the folder's index would bring every chart and viewer with these two.
import { fromDaftar, toBrowseQuery } from '$lib/components/data/table';
import type { CommandRunner, EntityDescription, HistoryLoader, ListLoader, Revealer, RowLoader, ValueLoader } from '$lib/components/patterns';
import type { FieldSchema, ObjectSchema, RecordDefinition } from '$lib/types';

/** A read-only schema of a table's columns, for a table with no record Definition (engine tables). */
function columnsSchema(t: Table): ObjectSchema {
	const type = (k: Table['columns'][number]['kind']) => (k === 'integer' || k === 'real' ? 'number' : k === 'boolean' ? 'boolean' : 'string');
	const props: Record<string, FieldSchema> = {};
	for (const c of t.columns) props[c.name] = { type: type(c.kind), 'x-label': c.label ?? c.name };
	return { type: 'object', 'x-order': t.columns.map((c) => c.name), properties: props };
}

/**
 * The description the patterns take (U9): the schema comes from the
 * record's Definition, or, for a table with no record, from its columns.
 * Commands are offered only on an editable entity table with a Definition
 * (ruling 4). `fields` is never set.
 */
export function describeRecord(def?: RecordDefinition, t?: Table): EntityDescription {
	const cols = t ? fromDaftar(t.columns).map((c, i) => ({ ...c, foreignKey: t.columns[i].foreign_key })) : [];
	const type = t && t.class === 'entity' && t.editable ? t.entity_type : null;
	const title = def ? `data.${def.title_field}` : t?.columns.find((c) => c.mask === 'visible' && !c.primary_key)?.name;
	const named = t ? (tableTitle(t) ?? ltrText(t.name)) : '';
	return {
		label: def?.label ?? named,
		labelPlural: def?.label_plural ?? named,
		columns: cols,
		titleColumn: title,
		schema: def?.schema ?? (t ? columnsSchema(t) : { type: 'object', properties: {} }),
		commands: type && def ? { create: `${type}.create`, update: `${type}.update`, delete: `${type}.delete` } : {}
	};
}

export const tableLoader =
	(table: string): ListLoader =>
	(q, search) =>
		browse(table, { ...toBrowseQuery(q), q: search || undefined }).then((p) => ({ rows: p.rows, next: p.next }));

export const rowLoader = (table: string): RowLoader => (key) => getRow(table, key);
export const historyLoader = (table: string): HistoryLoader => (key) => rowHistory(table, key).then((h) => h.items);

/** Calls `POST /v1/daftar/reveal`, which records `data.revealed`. */
export const revealer =
	(table: string): Revealer =>
	(row, column) =>
		reveal({ table, key: row.key, column: column.key }).then((r) => r.value);

/** The form starts from the entity's own read API (full data, as the entity screen shows it). */
export const valueLoader =
	(entityType: string): ValueLoader =>
	(row) =>
		getEntity(entityType, row.key).then((e) => ({ id: e.id, version: e.version, value: e.data }));

export const commandRunner: CommandRunner = (name, input) => runCommand(name, input);

/** The related row's page: `?by=<column>&v=<value>` (the page opens it by key or filters on it). */
export function linkTo(fk: ForeignKey, value: unknown): string | null {
	if (value === null || value === undefined) return null;
	const qs = new URLSearchParams({ by: fk.column, v: String(value) });
	return `${base}/daftar/t/${encodeURIComponent(fk.table)}?${qs}`;
}

/** Starts a CSV download of a blob. */
export function download(blob: Blob, name: string) {
	const url = URL.createObjectURL(blob);
	const a = document.createElement('a');
	a.href = url;
	a.download = name;
	document.body.append(a);
	a.click();
	a.remove();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
}
