import { bilingual } from '$lib/i18n';
import { MONEY as EN_MONEY } from './en/money';

/** Copy for money on the dashboard (ADR 00NN, M3b). */
export const MONEY = bilingual(
	{
		rial: 'ریال',
		closed: 'این بخش با ریال حساب می‌کند و برای سایتی که ارز دیگری دارد بسته است. چیزی از دست نرفته است؛ فقط وقتی سایت با ریال حساب کند باز می‌شود.'
	},
	EN_MONEY
);
