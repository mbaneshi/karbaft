import { getContext, setContext, type Snippet } from 'svelte';
import type { EntityInfo } from '$lib/types';

/**
 * What a route's own code adds to the record its document draws: rules of one
 * module that are not words of the document language. A document cannot name
 * them.
 */
export interface RecordRules {
	/** The head's name for a record that is not made yet. */
	newName?: string;
	/** The type as the form shows it: the module's hints on its fields. */
	worded?(info: EntityInfo): EntityInfo;
	/** What the person may leave empty is filled before a save. */
	prepare?(data: Record<string, unknown>, stored?: Record<string, unknown>): Promise<Record<string, unknown>>;
	/** Fields behind a closed «more» list, where the type has them. */
	folded?: string[];
	foldedLabel?: string;
	/** Where the record's list is, when it is not one step above the record's address. */
	list?: string;
	/** Drawn above the form. */
	above?: Snippet<[RecordAbove]>;
	/** A new record was saved: true when the route says so and goes on itself. */
	created?(row: { id: string; data: Record<string, unknown> }): boolean;
}

export interface RecordAbove {
	/** The form as it stands. */
	draft: Record<string, unknown>;
	saved: Record<string, unknown>;
	isNew: boolean;
	/** Saves the form with these fields set. */
	save(patch: Record<string, unknown>): void;
}

const KEY = Symbol('record-rules');
export const setRecordRules = (rules: RecordRules) => void setContext(KEY, rules);
export const useRecordRules = (): RecordRules => getContext<RecordRules | undefined>(KEY) ?? {};
