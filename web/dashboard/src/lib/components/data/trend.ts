/** Change against the previous period, for the stat card. */
export type Direction = 'up' | 'down' | 'same' | 'none';

export interface Trend {
	direction: Direction;
	/** |change| / previous, when there is a previous value that is not zero. */
	ratio: number | null;
}

export function trend(value: number, previous: number | null | undefined): Trend {
	if (previous === null || previous === undefined || !Number.isFinite(previous)) return { direction: 'none', ratio: null };
	if (value === previous) return { direction: 'same', ratio: 0 };
	if (previous === 0) return { direction: value > 0 ? 'up' : 'down', ratio: null };
	return { direction: value > previous ? 'up' : 'down', ratio: Math.abs(value - previous) / Math.abs(previous) };
}
