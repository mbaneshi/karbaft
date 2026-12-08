/** Copy for the agent chat panel and changeset cards. */
export const AGENT = {
	nav: 'دستیار',
	intro: 'به زبان ساده بگویید چه می‌خواهید. دستیار تغییرها را پیشنهاد می‌دهد و تا شما تأیید نکنید چیزی منتشر نمی‌شود.',
	send: 'ارسال',
	thinking: 'دستیار در حال نوشتن پاسخ است…',
	message: 'پیام شما',
	messageHint: 'کلید اینتر می‌فرستد؛ شیفت و اینتر با هم، خط تازه می‌سازد.',
	conversation: 'گفت‌وگو',
	you: 'شما',
	assistant: 'پاسخ دستیار',
	newConversation: 'گفت‌وگوی تازه',
	emptyTitle: 'از دستیار چه می‌خواهید؟',
	emptyText: 'یکی از این‌ها را امتحان کنید یا درخواست خودتان را بنویسید.',
	preview: 'پیش‌نمایش',
	approve: 'تأیید و انتشار',
	reject: 'رد',
	before: 'قبل',
	after: 'بعد',
	added: 'افزوده',
	published: 'منتشر شد',
	rejected: 'رد شد',
	viewPage: 'دیدن صفحه',
	pending: 'پیشنهادهای در انتظار',
	pendingIntro: 'پیش از انتشار، تغییرها را ببینید و تأیید یا رد کنید.',
	proposed: 'در انتظار تأیید',
	stale: 'کهنه',
	fieldTitle: 'عنوان',
	fieldSlug: 'نشانی',
	fieldPublished: 'منتشرشده',
	yes: 'بله',
	no: 'خیر',
	otherOps: 'کارهای دیگری که پیش‌نمایش ندارند'
} as const;

/** Example requests offered while the conversation is empty. */
export const AGENT_EXAMPLES = [
	'یک صفحهٔ «دربارهٔ ما» با معرفی کوتاه کسب‌وکار بساز.',
	'عنوان صفحهٔ اصلی را گرم‌تر و کوتاه‌تر کن.',
	'سه پرسش متداول دربارهٔ ساعت کاری و شیوهٔ تماس پیشنهاد بده.'
];

/** The accessible name of an example button. */
export const useExampleLabel = (t: string) => `نوشتن این درخواست: ${t}`;
