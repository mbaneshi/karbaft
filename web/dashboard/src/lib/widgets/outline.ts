// What the page editor's cards share (UI primitives stage 5b-2): the block
// shape at any depth and the editor-wide context each card reads.
import type { PageJournal } from '$lib/pageOps';
import type { BlockDef, Errors, FieldSchema } from '$lib/types';

export interface Block {
	id: string;
	type: string;
	/** Absent: the type's default layout. */
	variant?: string;
	props: Record<string, unknown>;
	/** Steps of the site's scales. */
	style?: Record<string, unknown>;
	/** What a block that reads shows (stage 4a); absent: its props decide. */
	bind?: Record<string, unknown>;
	/** What a block that acts runs (stage 4b); absent: its props decide. */
	on?: Record<string, unknown>;
	/** A container's blocks (stage 5b). */
	children?: Block[];
}

/** One picker group: a label and its block types. */
export interface PickGroup {
	label: string;
	defs: BlockDef[];
}

/** The editor-wide values every card of the outline reads. */
export interface OutlineCx {
	/** The blocks field id (`f-doc`). */
	id: string;
	field: FieldSchema;
	defs: BlockDef[];
	/** The picker's groups, containers left out while the page builder is off. */
	grouped: PickGroup[];
	errorCodes: Errors;
	/** The page builder's switch: selection and wrapping are offered only when on. */
	builder: boolean;
	journal?: PageJournal;
	announce: (text: string) => void;
	newId: (prefix?: string) => string;
}

export const isContainer = (def: BlockDef | undefined) => def?.accepts === 'page';

/** Whether any block of `list`, at any depth, is a container. */
export function holdsContainer(list: Block[] | undefined, defs: BlockDef[]): boolean {
	return (list ?? []).some((b) => isContainer(defs.find((d) => d.type === b.type)) || (b.children?.length ?? 0) > 0 || holdsContainer(b.children, defs));
}
