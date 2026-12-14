import { fromJalali, jalaliMonthLength, toJalali } from '$lib/jalali';

/** The ISO `YYYY-MM-DD` of a Jalali date; a day past the month's end is clamped to its last day. */
export function isoFromParts(y: number, m: number, d: number): string {
	const [gy, gm, gd] = fromJalali(y, m, Math.min(d, jalaliMonthLength(y, m)));
	return `${gy}-${String(gm).padStart(2, '0')}-${String(gd).padStart(2, '0')}`;
}

/** The Jalali parts of an ISO day; null when empty or malformed. */
export function partsOf(iso: string | null | undefined): [number, number, number] | null {
	const m = iso?.match(/^(\d{4})-(\d{2})-(\d{2})$/);
	return m ? toJalali(Number(m[1]), Number(m[2]), Number(m[3])) : null;
}
