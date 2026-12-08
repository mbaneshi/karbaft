import type { Cell, HistoryEntry } from '$lib/api/daftar';

export type Change =
	| { field: string; kind: 'added'; after: Cell }
	| { field: string; kind: 'removed'; before: Cell }
	| { field: string; kind: 'changed'; before: Cell; after: Cell }
	/** Masked or hidden on either side: whether it changed is not knowable here. */
	| { field: string; kind: 'masked' };

const shown = (c: Cell | undefined): c is { state: 'value'; value: unknown } => c?.state === 'value';

function same(a: unknown, b: unknown): boolean {
	return JSON.stringify(a) === JSON.stringify(b);
}

/**
 * The field changes from one version to the next. Masked and hidden cells
 * carry no value, so they are reported as `masked` (never compared, never
 * shown); unchanged visible fields are left out.
 */
export function diffCells(before: Record<string, Cell> | null, after: Record<string, Cell> | null): Change[] {
	const out: Change[] = [];
	const fields = [...new Set([...Object.keys(before ?? {}), ...Object.keys(after ?? {})])];
	for (const field of fields) {
		const b = before?.[field];
		const a = after?.[field];
		if ((b && !shown(b)) || (a && !shown(a))) {
			out.push({ field, kind: 'masked' });
		} else if (!b && a) out.push({ field, kind: 'added', after: a });
		else if (b && !a) out.push({ field, kind: 'removed', before: b });
		else if (shown(b) && shown(a) && !same(b.value, a.value)) out.push({ field, kind: 'changed', before: b, after: a });
	}
	return out;
}

/** History newest first, each entry paired with the version before it. */
export function pairs(items: HistoryEntry[]): { entry: HistoryEntry; prev: HistoryEntry | null }[] {
	const sorted = [...items].sort((a, b) => b.version - a.version);
	return sorted.map((entry, i) => ({ entry, prev: sorted[i + 1] ?? null }));
}
