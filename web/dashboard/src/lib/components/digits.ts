import { LOCALE } from '$lib/i18n';

const FA = '۰۱۲۳۴۵۶۷۸۹';
const AR = '٠١٢٣٤٥٦٧٨٩';

/** Latin digits to Persian digits (other characters unchanged); English keeps Latin digits. */
export function faDigits(v: string | number): string {
	if (LOCALE === 'en') return String(v);
	return String(v).replace(/[0-9]/g, (d) => FA[Number(d)]);
}

/** Persian and Arabic digits (and the Persian decimal/thousands marks) to Latin. */
export function latinDigits(s: string): string {
	return s
		.replace(/[۰-۹]/g, (d) => String(FA.indexOf(d)))
		.replace(/[٠-٩]/g, (d) => String(AR.indexOf(d)))
		.replace(/[٫]/g, '.')
		.replace(/[٬,]/g, '');
}

/** Parse what a person typed (any digit script); null when it is not a number. */
export function parseNumber(s: string): number | null {
	const t = latinDigits(s.trim());
	if (t === '' || !/^[-+]?(\d+\.?\d*|\.\d+)$/.test(t)) return null;
	const n = Number(t);
	return Number.isFinite(n) ? n : null;
}
