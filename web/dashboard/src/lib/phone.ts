import { latinDigits } from '$lib/components/digits';

/**
 * An Iranian mobile as the server stores it (`09xxxxxxxxx`), from what a
 * person typed: Persian or Latin digits, spaces and dashes, `+98`/`0098`/`0`.
 * Null when it is not a mobile number. The server checks again.
 */
export function normalizeMobile(raw: string): string | null {
	let d = latinDigits(raw).replace(/[\s\-()]/g, '');
	if (d.startsWith('+98')) d = d.slice(3);
	else if (d.startsWith('0098')) d = d.slice(4);
	else if (d.startsWith('98') && d.length === 12) d = d.slice(2);
	if (d.startsWith('0')) d = d.slice(1);
	return /^9\d{9}$/.test(d) ? `0${d}` : null;
}

/** A typed code with Latin digits only. */
export function codeDigits(raw: string): string {
	return latinDigits(raw).replace(/\D/g, '');
}
