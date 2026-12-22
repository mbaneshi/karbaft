import { faDigits } from '$lib/components/digits';
import { SALES } from '$lib/messages/sales';

/** Stored rials as grouped toman digits (ADR 0003), for the two sales screens. */
export const tomanDigits = (rial: number): string => faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, '٬'));

/** The same with the word «تومان». */
export const toman = (rial: number): string => SALES.toman(tomanDigits(rial));
