import { bilingual } from '$lib/i18n';
import { MONEY as EN_MONEY } from './en/money';
import { MONEY as PT_MONEY } from './pt/money';

/** Copy for money on the dashboard (ADR 0609, M3b). */
export const MONEY = bilingual(
	{
		rial: 'ریال',
		/** An amount while the site's currency is not known. */
		unknown: 'نامعلوم',
		closed: 'این بخش با ریال حساب می‌کند و برای سایتی که ارز دیگری دارد بسته است. چیزی از دست نرفته است؛ فقط وقتی سایت با ریال حساب کند باز می‌شود.'
	},
	EN_MONEY,
	PT_MONEY
);
