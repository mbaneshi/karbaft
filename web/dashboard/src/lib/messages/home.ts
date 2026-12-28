import { faDigits } from '$lib/components/digits';
import { bilingual } from '$lib/i18n';
import { HOME as EN_HOME } from './en/home';
import { HOME as PT_HOME } from './pt/home';

/** Copy for the operator home (#804) and for the rows its blocks draw. */
export const HOME = bilingual({
	/** The menu entry of the operator home while it is not the first screen. */
	nav: 'اتاق کنترل',
	title: 'اتاق کنترل',
	intro: 'آنچه منتظر تصمیم شماست، سرورها و سایت‌ها، درخواست‌های در جریان و کیف پول، در یک نگاه.',
	refresh: 'تازه‌سازی',
	/** Accepting a request from its row (#852). */
	acceptNamed: (site: string) => `تأیید ${site}`,
	siteRequest: 'درخواست سایت؛ منتظر تأیید',
	acceptTitle: 'این سایت ساخته شود؟',
	acceptText: (site: string) => `با تأیید، ساخت «${site}» روی سرور شروع می‌شود و پیوند ورود برای صاحب کسب‌وکار پیامک می‌شود.`,
	acceptConfirm: 'تأیید و ساخت',
	cancel: 'انصراف',
	/** The link, and the menu entry, to this site's own overview. */
	siteStatus: 'وضعیت همین سایت',
	/** At the control address, for anyone the screen is not for. */
	notHere: 'این صفحه فقط در اتاق کنترل است، برای کسی که اجازهٔ دیدن سرورها را دارد.',
	/** Under a list that shows only its first rows: how many more there are. */
	more: (n: number) => `و ${faDigits(n)} مورد دیگر`,
	/** A host whose last report is healthy and recent. */
	hostOk: 'سالم',
	/** A configured host the control room has not heard from yet. */
	hostNoReport: 'بدون گزارش',
	/** A site whose host is failing or silent: its last known state is only a memory. */
	siteUnknown: 'نامعلوم',
	sites: (n: number) => `${faDigits(n)} سایت`,
	sitesDown: (n: number, down: number) => `${faDigits(n)} سایت، ${faDigits(down)} آماده نیست`,
	/** The third figure of the money block: the sum of what every capability has cost. */
	spent: 'مصرف تا امروز',
	uses: (n: number) => `${faDigits(n)} بار استفاده`,
	/** The titles of the four blocks, and the empty list of requests (the screen document names these). */
	sections: { waiting: 'منتظر تصمیم', fleet: 'سرورها و سایت‌ها', requests: 'درخواست‌های در جریان', money: 'پول و مصرف' },
	noRequests: 'درخواستی در جریان نیست.',
	noRequestsText: 'درخواست‌های آماده و متوقف در «ساخت دمو» هستند.',
	/** The operator home's own copy of four words of the inbox and usage pages: see `ENGLISH_IN_PORTUGUESE` in the screens test. */
	approvals: 'صندوق تأیید',
	nothingWaiting: 'چیزی منتظر تصمیم شما نیست.',
	nothingWaitingText: 'هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید.',
	usageReport: 'گزارش مصرف'
}, EN_HOME, PT_HOME);
