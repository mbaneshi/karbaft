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

/** Doctors in the order the form offers them: by name. */
export const byName = (hours: Hours) => [...hours.providers].sort((a, b) => a.name.localeCompare(b.name, 'fa'));

/**
 * The form for one doctor (or, with none chosen, the first): the open days
 * and the hours of the first open day. `uneven` says other days differ, so
 * saving makes them all alike.
 */
export function fromHours(hours: Hours | null, doctor: string) {
	const found = hours?.providers.find((p) => p.id === doctor) ?? (hours ? byName(hours)[0] : undefined);
	const open = found?.days ?? [];
	const first = open[0]?.ranges ?? [];
	const days: Record<string, boolean> = Object.fromEntries(WEEK.map((d) => [d, open.some((o) => o.weekday === d)]));
	const ranges = [0, 1].map((i) => ({ start: first[i]?.start ?? '', end: first[i]?.end ?? '' }));
	const uneven = open.some((o) => JSON.stringify(o.ranges) !== JSON.stringify(first));
	return { days, ranges, uneven };
}

export interface Loss {
	name: string;
	/** Days this doctor would start or stop working. */
	opens: string[];
	closes: string[];
	/** Days whose times would change, grouped by what they are now. */
	times: { days: string[]; from: Range[] }[];
}

/**
 * What saving `input` changes that the form did not show: each doctor's own
 * days and times that differ from what was on screen (`shown`). A change the
 * owner made to what they saw is not listed.
 */
export function losses(
	hours: Hours,
	doctor: string,
	shown: ReturnType<typeof fromHours>,
	input: { days: string[]; ranges: Range[] }
): Loss[] {
	const seen = shown.ranges.filter((r) => r.start || r.end);
	const same = (a: Range[], b: Range[]) => JSON.stringify(a) === JSON.stringify(b);
	return byName(hours)
		.filter((p) => !doctor || p.id === doctor)
		.map((p) => {
			const loss: Loss = { name: p.name, opens: [], closes: [], times: [] };
			for (const day of WEEK) {
				const own = p.days.find((d) => d.weekday === day)?.ranges;
				const next = input.days.includes(day);
				if (!own) {
					if (next && !shown.days[day]) continue;
					if (next) loss.opens.push(day);
				} else if (!next) {
					if (!shown.days[day]) loss.closes.push(day);
				} else if (!same(own, seen) && !same(own, input.ranges)) {
					const group = loss.times.find((t) => same(t.from, own));
					if (group) group.days.push(day);
					else loss.times.push({ days: [day], from: own });
				}
			}
			return loss;
		})
		.filter((l) => l.opens.length || l.closes.length || l.times.length);
}
