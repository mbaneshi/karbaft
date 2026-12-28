/**
 * "One pattern, two businesses" (FD-27): the same list → detail and form
 * patterns serve a sales-like entity (order number, amount in rial, status)
 * and a case-like entity (case number, client, hearing date in Jalali).
 * Each business is an in-memory server: paged rows, masked personal fields
 * with reveal, history per row, and commands that validate like the real
 * command layer (422 `validation.failed` with `/data/<field>` codes,
 * `entity.conflict` on a stale version). Deterministic: no clock, no randomness.
 */
import type { Cell, HistoryEntry, Row } from '$lib/api/daftar';
import { Problem } from '$lib/api/core';
import type { FieldSchema, ObjectSchema } from '$lib/types';
import { page } from './local';
import type { CommandRunner, EntityDescription, HistoryLoader, ListLoader, Revealer, RowLoader, ValueLoader } from './types';

type Data = Record<string, unknown>;

export interface Business {
	entity: EntityDescription;
	load: ListLoader;
	loadRow: RowLoader;
	loadHistory: HistoryLoader;
	reveal: Revealer;
	loadValue: ValueLoader;
	run: CommandRunner;
	pageSize: number;
}

/** A record's schema in the order its form shows it (U9). */
const schemaOf = (properties: Record<string, FieldSchema>, required: string[]): ObjectSchema => ({
	type: 'object',
	required,
	'x-order': Object.keys(properties),
	properties
});
const choice = (label: string, values: string[]): FieldSchema => ({ type: 'string', 'x-label': label, enum: values, 'x-labels': values });

const SALE_STATUS = ['ثبت‌شده', 'پرداخت‌شده', 'ارسال‌شده', 'لغوشده'];
const CASE_STATUS = ['باز', 'در جریان', 'مختومه'];

export const SALES_ENTITY: EntityDescription = {
	label: 'سفارش',
	labelPlural: 'سفارش‌ها',
	titleColumn: 'number',
	columns: [
		{ key: 'number', label: 'شمارهٔ سفارش', kind: 'text', sortable: true, mask: 'visible' },
		{ key: 'customer', label: 'مشتری', kind: 'text', sortable: false, mask: 'masked' },
		{ key: 'amount', label: 'مبلغ (ریال)', kind: 'integer', sortable: true, mask: 'visible' },
		{ key: 'status', label: 'وضعیت', kind: 'text', sortable: true, mask: 'visible' }
	],
	schema: schemaOf(
		{
			number: { type: 'string', 'x-label': 'شمارهٔ سفارش' },
			customer: { type: 'string', 'x-label': 'مشتری' },
			amount: { type: 'integer', minimum: 1, 'x-label': 'مبلغ', 'x-money': true },
			status: choice('وضعیت', SALE_STATUS)
		},
		['number', 'amount']
	),
	commands: { create: 'order.create', update: 'order.update', delete: 'order.delete' }
};

export const CASE_ENTITY: EntityDescription = {
	label: 'پرونده',
	labelPlural: 'پرونده‌ها',
	titleColumn: 'number',
	columns: [
		{ key: 'number', label: 'شمارهٔ پرونده', kind: 'text', sortable: true, mask: 'visible' },
		{ key: 'client', label: 'موکل', kind: 'text', sortable: false, mask: 'masked' },
		{ key: 'hearing', label: 'تاریخ جلسه', kind: 'datetime', sortable: true, mask: 'visible' },
		{ key: 'status', label: 'وضعیت', kind: 'text', sortable: true, mask: 'visible' }
	],
	schema: schemaOf(
		{
			number: { type: 'string', 'x-label': 'شمارهٔ پرونده' },
			client: { type: 'string', 'x-label': 'موکل' },
			hearing: { type: 'string', 'x-label': 'تاریخ جلسه', 'x-widget': 'date' },
			status: choice('وضعیت', CASE_STATUS)
		},
		['number', 'hearing']
	),
	commands: { create: 'case.create', update: 'case.update', delete: 'case.delete' }
};

const PEOPLE = ['مریم احمدی', 'علی رضایی', 'زهرا کریمی', 'حسین موسوی', 'فاطمه حسینی', 'رضا محمدی'];
const day = (i: number) => new Date(Date.UTC(2026, 11, 10 + i * 3)).toISOString().slice(0, 10);

const SALES_DATA: Data[] = Array.from({ length: 12 }, (_, i) => ({
	number: String(1001 + i),
	customer: PEOPLE[i % PEOPLE.length],
	amount: ((i * 37) % 11) * 2_500_000 + 1_200_000,
	status: SALE_STATUS[i % SALE_STATUS.length]
}));

const CASE_DATA: Data[] = Array.from({ length: 12 }, (_, i) => ({
	number: String(2001 + i),
	client: PEOPLE[(i + 2) % PEOPLE.length],
	hearing: day(i),
	status: CASE_STATUS[i % CASE_STATUS.length]
}));

const invalid = (codes: Record<string, string>) =>
	new Problem({ status: 422, title: 'Invalid', detail: 'validation failed', code: 'validation.failed', error_codes: codes });

/** The field checks the real command layer would make (JSON-schema keywords). */
function validate(schema: ObjectSchema, data: Data): Record<string, string> {
	const codes: Record<string, string> = {};
	for (const [name, f] of Object.entries(schema.properties ?? {})) {
		const v = data[name];
		if (v === undefined || v === null || v === '') {
			if (schema.required?.includes(name)) codes[`/data/${name}`] = 'required';
		} else if (f.minimum !== undefined && (typeof v !== 'number' || v < f.minimum)) codes[`/data/${name}`] = 'minimum';
		else if (f.enum && !f.enum.includes(v as string)) codes[`/data/${name}`] = 'enum';
	}
	return codes;
}

/** One in-memory business serving the patterns. */
export function business(entity: EntityDescription, seed: Data[], pageSize = 5): Business {
	const store = new Map<string, { version: number; data: Data; history: HistoryEntry[] }>();
	let nextId = 1;
	let seq = 500;
	const cells = (data: Data): Record<string, Cell> =>
		Object.fromEntries(
			entity.columns.map((c) => [c.key, c.mask === 'masked' ? { state: 'masked' } : { state: 'value', value: data[c.key] ?? null }])
		) as Record<string, Cell>;
	const record = (id: string, version: number, data: Data, event: HistoryEntry['event']) => {
		const at = new Date(Date.UTC(2026, 11, 1, 8, version)).toISOString();
		store.get(id)!.history.push({ version, at, actor: 'u1', event, event_seq: ++seq, cells: cells(data) });
	};
	for (const d of seed) {
		const id = String(nextId++);
		store.set(id, { version: 1, data: { ...d }, history: [] });
		record(id, 1, d, 'created');
	}
	const rowOf = (id: string): Row => {
		const s = store.get(id)!;
		return { key: id, version: s.version, cells: cells(s.data) };
	};
	const found = (id: string) => {
		const s = store.get(id);
		if (!s) throw new Problem({ status: 404, title: 'Not found', detail: 'row not found', code: 'data.row_not_found' });
		return s;
	};

	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Data; version?: number };
		if (name === entity.commands.create) {
			const codes = validate(entity.schema, i.data ?? {});
			if (Object.keys(codes).length) throw invalid(codes);
			const id = String(nextId++);
			store.set(id, { version: 1, data: { ...i.data }, history: [] });
			record(id, 1, i.data!, 'created');
			return { id, version: 1 };
		}
		const s = found(i.id ?? '');
		if (i.version !== s.version)
			throw new Problem({ status: 409, title: 'Conflict', detail: 'stale', code: 'entity.conflict', current_version: s.version });
		if (name === entity.commands.update) {
			const codes = validate(entity.schema, i.data ?? {});
			if (Object.keys(codes).length) throw invalid(codes);
			s.data = { ...i.data };
			s.version++;
			record(i.id!, s.version, s.data, 'updated');
			return { version: s.version };
		}
		if (name === entity.commands.delete) {
			store.delete(i.id!);
			return {};
		}
		throw new Problem({ status: 404, title: 'Not found', detail: name, code: 'command.not_found' });
	};

	return {
		entity,
		pageSize,
		load: async (q, search) => page([...store.keys()].map(rowOf), q, search),
		loadRow: async (key) => (found(key), rowOf(key)),
		loadHistory: async (key) => [...found(key).history],
		reveal: async (row, column) => found(row.key).data[column.key] ?? null,
		loadValue: async (row) => {
			const s = found(row.key);
			return { id: row.key, version: s.version, value: { ...s.data } };
		},
		run
	};
}

export const SALES = business(SALES_ENTITY, SALES_DATA);
export const CASES = business(CASE_ENTITY, CASE_DATA);

/** The form fixtures: a new order, and an existing case to edit. */
export const FORM_SALES_NEW = { entity: SALES_ENTITY, run: business(SALES_ENTITY, SALES_DATA).run, idPrefix: 'fx-sales-' };
const formCases = business(CASE_ENTITY, CASE_DATA);
export const FORM_CASE_EDIT = {
	entity: CASE_ENTITY,
	run: formCases.run,
	id: '1',
	version: 1,
	value: { ...CASE_DATA[0] },
	title: String(CASE_DATA[0].number),
	idPrefix: 'fx-case-'
};
