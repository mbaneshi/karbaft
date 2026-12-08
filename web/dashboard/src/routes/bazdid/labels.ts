/** Display labels for Bazdid keys (device class, OS, browser, screen bucket, place). */
import type { PlaceRow } from '$lib/api/bazdid';
import { provinceName } from '$lib/components/data/choropleth';
import { faDigits } from '$lib/components/digits';
import { ltr } from '$lib/components/patterns/ReportPanel.data';
import { BAZDID } from '$lib/messages/bazdid';

export const deviceLabel = (k: string) => BAZDID.device[k] ?? k;
export const osLabel = (k: string) => BAZDID.osName[k] ?? k;
export const browserLabel = (k: string) => BAZDID.browser[k] ?? k;
export const screenLabel = (k: string) => faDigits(BAZDID.screen(k));

/** A path or host, isolated left to right inside Persian text. */
export const pathLabel = (p: string) => ltr(p);

let regions: Intl.DisplayNames | null = null;
/** A country's Persian name from its ISO 3166-1 code; «نامشخص» when empty. */
export function countryName(code: string): string {
	if (!code) return BAZDID.unknownPlace;
	try {
		regions ??= new Intl.DisplayNames(['fa'], { type: 'region' });
		return regions.of(code) ?? code;
	} catch {
		return code;
	}
}

/** City, else the province as a whole («استان تهران»), else country. */
export function placeLabel(r: PlaceRow): string {
	if (r.city) return r.city;
	if (r.province) return BAZDID.provinceTotal(provinceName(r.province));
	return countryName(r.country);
}

/** «۱۲ ردیف دیگر …», or nothing. */
export const moreNote = (n: number | undefined) => (n ? BAZDID.more(faDigits(String(n))) : undefined);
