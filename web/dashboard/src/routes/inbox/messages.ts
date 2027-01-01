import { bilingual } from '$lib/i18n';
import { moduleInboxSources } from '$lib/moduleTexts';
import { INBOX as EN_INBOX } from '$lib/messages/en/inbox';
import { INBOX as PT_INBOX } from '$lib/messages/pt/inbox';

/** Copy for the approvals inbox. */
const OWN_INBOX = bilingual(
	{
		title: 'صندوق تأیید',
		intro: 'هرچه منتظر تصمیم شماست، قدیمی‌ترین‌ها اول. تا تأیید نکنید، هیچ کاری انجام نمی‌شود.',
		sources: {
			proposal: 'پیشنهاد دستیار',
			changeset: 'تغییر صفحه',
		} as Record<string, string>,
		approve: 'تأیید',
		reject: 'رد',
		send: 'بفرست',
		setAside: 'نه، کنار بگذار',
		notSent: 'چیزی فرستاده نشد. این مورد دیگر به این پیام نیاز ندارد یا قانون‌های ارسال اکنون اجازه نمی‌دهند.',
		review: 'باز کردن و بررسی',
		filed: 'ثبت‌شده',
		expires: 'مهلت',
		untrusted: 'از محتوای بیرونی',
		stale: 'صفحه پس از این پیشنهاد عوض شده',
		empty: 'چیزی منتظر تصمیم شما نیست.',
		emptyText: 'هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید.',
		refreshFailed: 'فهرست به‌روز نشد؛ صفحه را دوباره باز کنید.',
		partial: 'بخشی از فهرست در دسترس نیست.',
		notDoneHere: 'این مورد از اینجا انجام نشد؛ صفحهٔ خودش را باز کنید.',
		command: 'فرمان',
		input: 'ورودی',
		pages: 'صفحه‌ها',
		channel: 'کانال',
		channels: { bale: 'بله', sms: 'پیامک', manual: 'دستی' } as Record<string, string>,
		reason: 'دلیل',
		previewTitle: 'تغییرها',
		field: 'فیلد',
		before: 'قبل',
		after: 'بعد',
		empty_value: 'خالی',
		previewUnavailable: 'پیش‌نمایش در دسترس نیست',
		held: 'اگر اکنون تأیید کنید فرستاده نمی‌شود:',
		heldWhy: {
			quiet_hours: 'ساعت سکوت است یا نزدیک است.',
			cap_daily: 'سقف پیام امروز پر شده است.',
			do_not_contact: 'این شماره گفته است تماس نگیرید.',
			unreadable_no: 'پرونده‌ای خوانده نمی‌شود و شاید در آن نوشته باشد «تماس نگیرید»؛ تا درست نشود پیامی نمی‌رود. از «پیام به مشتریان» درستش کنید.',
			optout_missing: 'خط لغو در تنظیمات پیام نوشته نشده است.',
			needs_mobile: 'شمارهٔ موبایل معتبری ندارد.',
			body_too_long: 'متن پیام بلند است.'
		},
		noChange: 'این پیشنهاد چیزی را عوض نمی‌کند.',
		deletes: 'با تأیید، این مورد حذف می‌شود.',
		record: 'مورد',
		newRecord: 'تازه',
		listSep: '، ',
		yes: 'بله',
		no: 'خیر',
		photos: (n: string) => `${n} عکس`,
		removed: (field: string) => `${field}: حذف می‌شود`,
		askedBy: 'درخواست از',
		askers: {
			assistant: 'دستیار',
			proactive: 'یادآوری پیگیری',
			engine: 'کار خودکار',
			mcp: 'برنامهٔ هوش مصنوعی بیرونی',
			api: 'برنامهٔ بیرونی با کلید دسترسی'
		} as Record<string, string>,
		blocked: {
			expired: 'مهلت این پیشنهاد گذشته است و دیگر تأیید نمی‌شود.',
			module_off: 'این بخش خاموش است؛ تا روشن نشود تأیید کار نمی‌کند.',
			changed: 'اکنون تأیید نمی‌شود: مورد پس از این پیشنهاد عوض شده یا ورودی دیگر پذیرفته نیست.'
		},
		actionLabel: (action: string, source: string) => `${action}: ${source}`
	},
	EN_INBOX,
	PT_INBOX
);

/** The inbox's words; the name of a module's source is its own (routes/<module>/texts.ts). */
export const INBOX = { ...OWN_INBOX, sources: { ...OWN_INBOX.sources, ...moduleInboxSources } as Record<string, string> };
