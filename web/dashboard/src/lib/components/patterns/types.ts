/**
 * The description a pattern takes (FD-27): what an entity looks like in a
 * list, in its detail and in its form, and which commands change it. The
 * patterns know nothing else about the entity; a screen (Daftar, a pack)
 * builds this description and passes it in.
 */
import type { Filter, ForeignKey, HistoryEntry, Row } from '$lib/api/daftar';
import type { ObjectSchema } from '$lib/types';
import type { Option } from '../types';
import type { TableColumn, TablePage, TableQuery } from '../data/table';

/** A list/detail column: a table column, plus where its value links to. */
export interface PatternColumn extends TableColumn {
	/** The related row, when the column refers to another table. */
	foreignKey?: ForeignKey | null;
}

export type FieldKind = 'text' | 'textarea' | 'number' | 'rial' | 'date' | 'select' | 'boolean';

/** One form field; `name` is the key in the command's `data`. */
export interface EntityField {
	name: string;
	label: string;
	kind: FieldKind;
	required?: boolean;
	/** For `select`. */
	options?: Option[];
	hint?: string;
}

/** Command names, run through `POST /v1/commands/{name}`. A missing name means the operation is not offered. */
export interface EntityCommands {
	/** Input `{ data }` → `{ id, version }`. */
	create?: string;
	/** Input `{ id, data, version }` → `{ version }`. */
	update?: string;
	/** Input `{ id, version }` → `{}`. */
	delete?: string;
}

export interface EntityDescription {
	/** Singular and plural Persian names. */
	label: string;
	labelPlural: string;
	columns: PatternColumn[];
	/** The column that names a row in the detail title; the row key is the fallback. */
	titleColumn?: string;
	/**
	 * The record's JSON schema (U9: from its Definition, `describeRecord`),
	 * rendered by `SchemaForm` when no `fields` are given.
	 */
	schema: ObjectSchema;
	/** The text of each wording key the record or its screen names, in the reader's language. */
	words?: Record<string, string>;
	/**
	 * Kit controls in place of the schema's form, only where a field kind has
	 * no schema keyword (the gallery's rial field); `describeRecord` never sets it.
	 */
	fields?: EntityField[];
	commands: EntityCommands;
}

/** What a list shows now: the applied search, the filters and the visible columns. */
export interface ListState {
	q: string;
	filters: Filter[];
	visible: string[];
}

/** The list's loader: a table query plus the search text. */
export type ListLoader = (q: TableQuery, search: string) => Promise<TablePage>;
export type RowLoader = (key: string) => Promise<Row>;
export type HistoryLoader = (key: string) => Promise<HistoryEntry[]>;
export type Revealer = (row: Row, column: PatternColumn) => Promise<unknown>;
/** The form's starting point for an existing row: the full `data` (unmasked) and its version. */
export type ValueLoader = (row: Row) => Promise<{ id: string; version: number; value: Record<string, unknown> }>;
/** Runs a command by name; rejects with a `Problem`. */
export type CommandRunner = (name: string, input: unknown) => Promise<Record<string, unknown>>;
/** Where a foreign-key value leads; null for no link. */
export type Linker = (fk: ForeignKey, value: unknown) => string | null;
