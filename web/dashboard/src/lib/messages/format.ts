import { bilingual } from '$lib/i18n';
import { rial as enRial } from './en/format';
import { rial as ptRial } from './pt/format';

/** An integer rial amount in Persian digits, e.g. «۱۲٬۰۰۰ ریال» (English: "12,000 rials"). */
export const rial = bilingual((n: number) => `${n.toLocaleString('fa-IR')} ریال`, enRial, ptRial);
