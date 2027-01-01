import { bilingual } from '$lib/i18n';
import { rial as enRial } from './en/format';
import { rial as ptRial } from './pt/format';

/**
 * Goes before a Persian amount below zero. The browser writes a negative with a hidden left-to-right mark
 * first; a cell that takes its direction from its first letter then reads the unit before the number.
 */
export const beforeNegative = (n: number): string => (n < 0 ? '\u200f' : '');

/** An integer rial amount in Persian digits, e.g. «۱۲٬۰۰۰ ریال» (English: "12,000 rials"). */
export const rial = bilingual((n: number) => `${beforeNegative(n)}${n.toLocaleString('fa-IR')} ریال`, enRial, ptRial);
