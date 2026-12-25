import { bilingual } from '$lib/i18n';
import { CHANNELS as EN_CHANNELS } from './en/channels';

/** Copy for the conversations screen: SMS and Bale threads, sending and replying by hand. */
export const CHANNELS = bilingual(
	{
		title: 'گفتگوها',
		intro: 'گفتگوی پیامکی و بله با مشتریان؛ هر پیام مرحله واقعی خودش را دارد.',
		tabs: 'بخش‌ها',
		threadsTab: 'گفتگوها',
		logTab: 'گزارش ارسال',
		smsChip: (on: boolean) => `پیامک ${on ? '✓' : '✗'}`,
		baleChip: (on: boolean) => `بله ${on ? '✓' : '✗'}`,
		channels: { sms: 'پیامک', bale: 'بله' } as Record<string, string>,
		newConversation: 'گفتگوی تازه',
		searchContact: 'جستجوی مخاطب',
		noContacts: 'مخاطبی پیدا نشد.',
		contact: 'مخاطب',
		channel: 'کانال',
		purpose: 'هدف',
		purposes: { service: 'خدمات', marketing: 'تبلیغات' } as Record<string, string>,
		start: 'شروع گفتگو',
		cancel: 'انصراف',
		empty: 'هنوز گفتگویی نیست.',
		emptyText: 'با «گفتگوی تازه» برای یکی از مخاطبان پیام بفرستید.',
		pick: 'یک گفتگو را باز کنید.',
		unread: (n: number) => `${n.toLocaleString('fa-IR')} نخوانده`,
		unknownContact: 'مخاطب نامشخص',
		openCard: 'کارت مخاطب',
		message: 'پیام',
		send: 'ارسال',
		sending: 'در حال ارسال…',
		sent: 'پیام در صف ارسال قرار گرفت.',
		noMessages: 'پیامی نیست.',
		in: 'دریافتی',
		out: 'ارسالی',
		stages: {
			queued: 'در صف',
			sent: 'فرستاده شد',
			delivered: 'رسید',
			undelivered: 'نرسید',
			unknown: 'نامعلوم',
			failed: 'ناموفق',
			refused: 'رد شد'
		} as Record<string, string>,
		allStages: 'همه مرحله‌ها',
		stage: 'مرحله',
		logEmpty: 'پیامی با این مرحله نیست.',
		loadFailed: 'گفتگوها بارگذاری نشد.',
		retry: 'دوباره',
		generic: 'این پیام فرستاده نشد.',
		refusals: {
			do_not_contact: 'این مخاطب نخواسته پیامی دریافت کند.',
			quiet_hours: 'اکنون ساعت سکوت است؛ بعداً بفرستید.',
			daily_cap: 'سقف ارسال امروز پر شده است.',
			cap_daily: 'سقف ارسال امروز پر شده است.',
			body_too_long: 'متن پیام بیش از حد بلند است.',
			needs_mobile: 'این مخاطب شماره موبایل ندارد.',
			needs_bale_id: 'این مخاطب شناسه بله ندارد.',
			needs_started_chat: 'در بله فقط به کسی می‌توان پیام داد که اول به ربات شما نوشته باشد.',
			no_offers_consent: 'این مخاطب برای پیام تبلیغاتی رضایت نداده است.',
			no_contact: 'این مخاطب دیگر وجود ندارد.',
			optout_missing: 'جمله لغو عضویت در تنظیمات پیامک نیست.',
			crm_unavailable: 'بخش مشتریان در دسترس نیست.'
		} as Record<string, string>
	},
	EN_CHANNELS
);

export const CHANNELS_REFUSALS = CHANNELS.refusals;
