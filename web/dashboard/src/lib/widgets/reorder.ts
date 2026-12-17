/** A copy of `list` with the item at `from` moved to `to`; the same order for a move that goes nowhere. */
export function reorder<T>(list: T[], from: number, to: number): T[] {
	const out = [...list];
	if (from === to || from < 0 || to < 0 || from >= out.length || to >= out.length) return out;
	const [item] = out.splice(from, 1);
	out.splice(to, 0, item);
	return out;
}

/** Where a dragged item lands: how many items have their middle above the pointer's `y`. */
export function dropIndex(rects: { top: number; height: number }[], y: number): number {
	return rects.filter((r) => r.top + r.height / 2 < y).length;
}
