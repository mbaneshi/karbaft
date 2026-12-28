/**
 * A module's records read as what list-detail takes: the columns are the
 * record's own fields (its schema, in `x-order`), every value as the record's
 * read gives it, and the writes are the record's commands.
 */
import type { Row } from '$lib/api/daftar';
import { getEntity, revisions } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
import { moduleDashboard, readPage, type ModuleRead } from '$lib/api/moduleReads';
import type { TableColumn } from '$lib/components/data';
import { may, mayDelete } from '$lib/session.svelte';
import type { EntityInfo, EntityRow, FieldSchema } from '$lib/types';
import { commandRunner } from '../../routes/daftar/describe';
import type { RecordsSource } from './reads';

function kindOf(field: FieldSchema): TableColumn['kind'] {
	const type = ([] as unknown[]).concat((field as { type?: unknown }).type);
	if (type.includes('boolean')) return 'boolean';
	if (type.includes('integer')) return 'integer';
	if (type.includes('number')) return 'real';
	return type.includes('string') ? 'text' : 'json';
}

/** A column narrows only by a filter the read declares, and only to one value. */
function columnsOf(info: EntityInfo, read: ModuleRead): TableColumn[] {
	const properties = info.schema.properties ?? {};
	const order = (info.schema as { 'x-order'?: string[] })['x-order'] ?? Object.keys(properties);
	return order
		.filter((name) => properties[name] && !properties[name]['x-hidden'])
		.map((name) => ({
			key: `data.${name}`,
			label: properties[name]['x-label'] ?? name,
			kind: kindOf(properties[name]),
			sortable: false,
			ops: read.filters.includes(name) ? ['eq'] : []
		}));
}

const rowOf = (e: EntityRow, columns: string[]): Row => ({
	key: e.id,
	version: e.version,
	cells: Object.fromEntries(columns.map((c) => [c, { state: 'value', value: (e.data as Record<string, unknown>)?.[c.slice(5)] ?? null }]))
});

export async function moduleRecords(name: string, fixed: Record<string, unknown>): Promise<RecordsSource> {
	const [{ reads, words }, all] = await Promise.all([moduleDashboard(), modules()]);
	const read = reads.find((r) => r.name === name);
	const info = all.filter((m) => m.enabled).flatMap((m) => m.entities).find((e) => e.type === read?.record);
	if (!read || !info) throw new Error(`no read ${name}`);
	const columns = columnsOf(info, read);
	const names = columns.map((c) => c.key);
	const type = info.type;
	const write = may(`${type}:write`);
	return {
		entity: {
			label: info.label,
			labelPlural: info.label_plural,
			columns,
			titleColumn: `data.${info.title_field}`,
			schema: info.schema,
			words,
			commands: {
				create: write ? `${type}.create` : undefined,
				update: write ? `${type}.update` : undefined,
				delete: mayDelete(type) ? `${type}.delete` : undefined
			}
		},
		async load(q, search) {
			const where = { ...fixed, ...Object.fromEntries(q.filters.filter((f) => f.op === 'eq').map((f) => [f.column.slice(5), f.value])) };
			const page = await readPage(name, { q: search || undefined, after: q.after, where, count: q.count });
			return { rows: page.items.map((e) => rowOf(e, names)), next: page.next, count: page.count, total: page.total };
		},
		loadRow: (key) => getEntity(type, key).then((e) => rowOf(e, names)),
		loadHistory: (key) =>
			revisions(type, key).then((items) =>
				items.map((r) => ({
					version: r.version,
					at: r.at,
					actor: r.actor_name ?? r.actor,
					event: r.event as 'created' | 'updated' | 'deleted',
					event_seq: null,
					cells: rowOf({ id: key, version: r.version, data: r.data ?? {} } as EntityRow, names).cells
				}))
			),
		loadValue: write ? (row) => getEntity(type, row.key).then((e) => ({ id: e.id, version: e.version, value: e.data })) : undefined,
		run: commandRunner
	};
}
