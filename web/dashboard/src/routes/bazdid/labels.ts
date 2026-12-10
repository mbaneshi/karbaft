/** Display labels for Bazdid keys (device class, OS, browser, screen bucket, place). */
import type { PlaceRow } from '$lib/api/bazdid';
import { countryName as regionName, provinceName } from '$lib/components/data/choropleth';
import { faDigits } from '$lib/components/digits';
import { ltr } from '$lib/components/patterns/ReportPanel.data';
import { BAZDID } from '$lib/messages/bazdid';

export const deviceLabel = (k: string) => BAZDID.device[k] ?? k;
export const osLabel = (k: string) => BAZDID.osName[k] ?? k;
export const browserLabel = (k: string) => BAZDID.browser[k] ?? k;
export const screenLabel = (k: string) => faDigits(BAZDID.screen(k));

/** A path or host, isolated left to right inside Persian text. */
export const pathLabel = (p: string) => ltr(p);

/** A country's Persian name from its ISO 3166-1 code; «نامشخص» when empty. */
export const countryName = (code: string): string => (code ? regionName(code) : BAZDID.unknownPlace);

/**
 * «شهر تهران» for a city, «کل استان تهران» for a province's total (which
 * includes its cities), else the country: the two Tehran rows never read alike.
 */
export function placeLabel(r: PlaceRow): string {
	if (r.city) return BAZDID.city(r.city);
	if (r.province) return BAZDID.provinceTotal(provinceName(r.province));
	return countryName(r.country);
}

/** «۱۲ ردیف دیگر …», or nothing. */
export const moreNote = (n: number | undefined) => (n ? BAZDID.more(faDigits(String(n))) : undefined);
