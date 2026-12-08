/**
 * Data shapes the data components accept (spec FD-27, "data and operation
 * contract"): series, ranking and records. Scalars are plain numbers.
 */

/** One value on a category axis; `x` is a `YYYY-MM-DD` day (shown in Jalali) or a label. */
export interface Point {
	x: string;
	y: number;
}

/** A named series; every series in one chart shares the same `x` values, in order. */
export interface Series {
	id: string;
	label: string;
	points: Point[];
}

/** One row of a ranking: a key, an optional display label and a value. */
export interface Rank {
	key: string;
	label?: string;
	value: number;
}

/** A stacked series over shared categories: `values[i]` belongs to `categories[i]`. */
export interface StackSeries {
	id: string;
	label: string;
	values: number[];
}
