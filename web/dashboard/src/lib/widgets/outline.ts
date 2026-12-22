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
	/** The piece version an instance is linked to (stage 5c). */
	version?: number;
	/** A container's blocks (stage 5b); an instance's slot fills (stage 5c). */
	children?: Block[];
}

/** The context key under which the page editor offers what saves at once (stage 5c-2). */
export const PIECE_ACTIONS = Symbol('piece actions');

/** What the page editor does for a piece's card. */
export interface PieceActions {
	/** Saves the page with the instance `id` detached, then reloads it. */
	detach: (id: string) => Promise<void>;
	/** Reloads the saved page (after an approved update of every page). */
	reload: () => Promise<void>;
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
	/** The site's pieces, every version (stage 5c-2); empty until loaded, and while nothing needs them. */
	pieces: BlockDef[];
	/** The base catalogue's twins at their version (stage 5d); empty until loaded. */
	twins: BlockDef[];
	/** Reads the library again (after a piece is saved). */
	refreshPieces: () => Promise<void>;
	actions?: PieceActions;
	announce: (text: string) => void;
	newId: (prefix?: string) => string;
}

export const isContainer = (def: BlockDef | undefined) => def?.accepts === 'page';

/** Whether any block of `list`, at any depth, is a container. */
export function holdsContainer(list: Block[] | undefined, defs: BlockDef[]): boolean {
	return (list ?? []).some((b) => isContainer(defs.find((d) => d.type === b.type)) || (b.children?.length ?? 0) > 0 || holdsContainer(b.children, defs));
}

/** The twin a new block of `type` is placed as: with the page builder on only (stage 5d). */
export const twinOf = (cx: OutlineCx, type: string) => (cx.builder ? cx.twins.find((t) => t.type === type) : undefined);

/** The piece entry of `type` at `version`, or the latest when `version` is absent. */
export function pieceOf(cx: OutlineCx, type: string, version?: number): BlockDef | undefined {
	const all = cx.pieces.filter((p) => p.type === type);
	if (version !== undefined) return all.find((p) => p.version === version);
	return all.reduce<BlockDef | undefined>((a, p) => (!a || (a.version ?? 0) < (p.version ?? 0) ? p : a), undefined);
}
