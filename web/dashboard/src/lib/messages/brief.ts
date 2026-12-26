import { bilingual } from '$lib/i18n';
import { BRIEF as EN_BRIEF } from './en/brief';
import { BRIEF as PT_BRIEF } from './pt/brief';

/** Copy for the daily brief card on the dashboard home. */
export const BRIEF = bilingual(
	{
		title: 'گزارش امروز',
		quiet: 'امروز چیزی منتظر شما نیست.',
		proposal: 'یک پیشنهاد برای شما',
		to: { sms: 'پیامک به', bale: 'بله به' },
		why: {
			lead: (days: string) => `${days} روز است بی‌پاسخ مانده`,
			tomorrow: 'فرداست و هنوز تأیید نشده',
			today: 'امروز است و هنوز تأیید نشده',
			offer: 'پیشنهاد قیمت را باز کرده و جواب نداده'
		},
		approveBooking: 'نوبت را تأیید کن',
		edit: 'دیدن در صندوق',
		others: (n: string) => `و ${n} مورد دیگر در صندوق تأیید`,
		done: { sent: 'در صف ارسال قرار گرفت', set_aside: 'کنار گذاشته شد' }
	},
	EN_BRIEF,
	PT_BRIEF
);
