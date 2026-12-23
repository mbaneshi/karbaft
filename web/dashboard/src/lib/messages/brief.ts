import { bilingual } from '$lib/i18n';
import { BRIEF as EN_BRIEF } from './en/brief';

/** Copy for the daily brief card on the dashboard home. */
export const BRIEF = bilingual(
	{
		title: 'گزارش امروز',
		quiet: 'امروز چیزی منتظر شما نیست.',
		proposal: 'یک پیشنهاد برای شما',
		to: 'گیرنده',
		sent: 'تأیید شد؛ پیام در صف ارسال است.'
	},
	EN_BRIEF
);
