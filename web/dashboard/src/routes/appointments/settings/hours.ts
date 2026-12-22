/** The working-hours card's shapes and pure helpers (`appointment.hours.*`). */
export const WEEK = ['sat', 'sun', 'mon', 'tue', 'wed', 'thu', 'fri'] as const;

export interface Range {
	start: string;
	end: string;
}
export interface Hours {
	providers: { id: string; name: string; days: { weekday: string; ranges: Range[] }[]; dated_rules: number }[];
	same: boolean;
	extra_openings: number;
	inactive_with_hours: number;
}
export interface HoursResult {
	saved: boolean;
	providers: number;
	changed: string[];
	bookings_outside: number;
	closed_days: string[];
}

/** «۱۶», «16», «۱۶:۳۰» → `HH:MM`; anything else is left for the server to refuse. */
export function asTime(text: string): string {
	const latin = text
		.trim()
		.replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x06f0))
		.replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x0660));
	const m = /^(\d{1,2})(?::(\d{2}))?$/.exec(latin);
	return m ? `${m[1].padStart(2, '0')}:${m[2] ?? '00'}` : latin;
}

/**
 * The form for one doctor (or, with none chosen, the first): the open days
 * and the hours of the first open day. `uneven` says other days differ, so
 * saving makes them all alike.
 */
export function fromHours(hours: Hours | null, doctor: string) {
	const found = hours?.providers.find((p) => p.id === doctor) ?? hours?.providers[0];
	const open = found?.days ?? [];
	const first = open[0]?.ranges ?? [];
	const days: Record<string, boolean> = Object.fromEntries(WEEK.map((d) => [d, open.some((o) => o.weekday === d)]));
	const ranges = [0, 1].map((i) => ({ start: first[i]?.start ?? '', end: first[i]?.end ?? '' }));
	const uneven = open.some((o) => JSON.stringify(o.ranges) !== JSON.stringify(first));
	return { days, ranges, uneven };
}
