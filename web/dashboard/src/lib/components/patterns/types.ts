/**
 * The description a pattern takes (FD-27): what an entity looks like in a
 * list, in its detail and in its form, and which commands change it. The
 * patterns know nothing else about the entity; a screen (Daftar, a pack)
 * builds this description and passes it in.
 */
import type { Filter, ForeignKey, HistoryEntry, Row } from '$lib/api/daftar';
import type { ObjectSchema } from '$lib/types';
import type { TableColumn, TablePage, TableQuery } from '../data/table';

/** A list/detail column: a table column, plus where its value links to. */
export interface PatternColumn extends TableColumn {
	/** The related row, when the column refers to another table. */
	foreignKey?: ForeignKey | null;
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
	/** The record's JSON schema (U9: from its Definition, `describeRecord`), rendered by `SchemaForm`. */
	schema: ObjectSchema;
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
