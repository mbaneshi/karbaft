import { latinDigits } from '$lib/components/digits';

/**
 * What a person typed as a mobile number, ready to send: Latin digits, without
 * spaces, dashes and brackets, the country code kept as typed. Null when it
 * cannot be a phone number at all. Which numbers this site takes is the
 * server's answer: it knows the site's country, this screen does not.
 */
export function phoneToSend(raw: string): string | null {
	const d = latinDigits(raw).replace(/[\s\-()]/g, '');
	return /^\+?\d{8,17}$/.test(d) ? d : null;
}

/** A typed code with Latin digits only. */
export function codeDigits(raw: string): string {
	return latinDigits(raw).replace(/\D/g, '');
}
