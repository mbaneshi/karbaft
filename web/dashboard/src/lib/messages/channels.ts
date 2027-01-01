import { bilingual } from '$lib/i18n';
import { CHANNELS as EN_CHANNELS } from './en/channels';
import { CHANNELS as PT_CHANNELS } from './pt/channels';

/** Copy for the conversations screen: SMS and Bale threads, sending and replying by hand. */
export const CHANNELS = bilingual(
	{
		title: 'گفتگوها',
		tabs: 'بخش‌ها',
		threadsTab: 'گفتگوها',
		logTab: 'گزارش ارسال',
		smsChip: (on: boolean) => `پیامک ${on ? '✓' : '✗'}`,
		baleChip: (on: boolean) => `بله ${on ? '✓' : '✗'}`,
		channels: { sms: 'پیامک', bale: 'بله' } as Record<string, string>,
		newConversation: 'گفتگوی تازه',
		searchContact: 'جستجوی مخاطب',
		noContacts: 'مخاطبی پیدا نشد.',
		channel: 'کانال',
		purpose: 'هدف',
		purposes: { service: 'خدمات', marketing: 'تبلیغات' } as Record<string, string>,
		start: 'شروع گفتگو',
		cancel: 'انصراف',
		empty: 'هنوز گفتگویی نیست.',
		emptyText: 'با «گفتگوی تازه» برای یکی از مخاطبان پیام بفرستید.',
		pick: 'یک گفتگو را باز کنید.',
		unread: (n: number) => `${n.toLocaleString('fa-IR')} نخوانده`,
		unnamedContact: 'مخاطب بی‌نام',
		contactRemoved: 'مخاطب این گفتگو از فهرست مشتریان حذف شده است.',
		received: 'پیام دریافتی',
		baleLater: 'پس از راه‌اندازی دریافت پیام بله',
		count: (n: number, max: number) => `${n.toLocaleString('fa-IR')} از ${max.toLocaleString('fa-IR')} نویسه`,
		message: 'پیام',
		send: 'ارسال',
		sending: 'در حال ارسال…',
		sent: 'پیام در صف ارسال قرار گرفت.',
		noMessages: 'پیامی نیست.',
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
		generic: 'این پیام فرستاده نشد.',
		refusals: {
			do_not_contact: 'این مخاطب نخواسته پیامی دریافت کند.',
			unreadable_no: 'پرونده‌ای خوانده نمی‌شود و شاید در آن نوشته باشد «تماس نگیرید»؛ تا درست نشود پیامی نمی‌رود. از «پیام به مشتریان» درستش کنید.',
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
			crm_unavailable: 'بخش مشتریان در دسترس نیست.',
			contact_gone: 'این مخاطب دیگر وجود ندارد.',
			limits_unavailable: 'سقف ارسال امروز خوانده نشد؛ کمی بعد دوباره بفرستید.'
		} as Record<string, string>
	},
	EN_CHANNELS,
	PT_CHANNELS
);

export const CHANNELS_REFUSALS = CHANNELS.refusals;
