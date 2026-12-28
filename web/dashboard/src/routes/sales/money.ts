import { faDigits } from '$lib/components/digits';
import { LATIN } from '$lib/i18n';
import { SALES } from './messages';

/** Stored rials as grouped toman digits (ADR 0003), for the two sales screens. */
export const tomanDigits = (rial: number): string => faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, LATIN ? ',' : '٬'));

/** The same with the word «تومان». */
export const toman = (rial: number): string => SALES.toman(tomanDigits(rial));
