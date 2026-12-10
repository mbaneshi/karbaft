import { PROVINCES } from './iranProvinces';
import type { Rank } from './types';

/** Bin a value into one of five sequential steps against the largest value; -1 for no data. */
export function bin(value: number | undefined, max: number): number {
	if (value === undefined || value <= 0 || max <= 0) return -1;
	return Math.min(4, Math.floor((value / max) * 5 - 1e-9));
}

/** Province name for an ISO 3166-2 code; the code itself when unknown. */
export function provinceName(code: string): string {
	return PROVINCES.find((p) => p.code === code)?.name ?? code;
}

/** Sum a ranking by province (Bazdid's places can repeat a province per city). */
export function byProvince(rows: Rank[]): Map<string, number> {
	const m = new Map<string, number>();
	for (const r of rows) m.set(r.key, (m.get(r.key) ?? 0) + r.value);
	return m;
}

let regions: Intl.DisplayNames | null = null;
/** A country's Persian name from its ISO 3166-1 alpha-2 code; the code itself when unknown. */
export function countryName(code: string): string {
	if (!code) return code;
	try {
		regions ??= new Intl.DisplayNames(['fa'], { type: 'region' });
		return regions.of(code) ?? code;
	} catch {
		return code;
	}
}
