import { bilingual } from '$lib/i18n';
import { rial } from './format';
import { AGENT as EN_AGENT, stoppedReply as EN_stoppedReply, AGENT_EXAMPLES as EN_AGENT_EXAMPLES, useExampleLabel as EN_useExampleLabel, viewNth as EN_viewNth } from './en/agent';

/** Copy for the agent chat panel and changeset cards. */
export const AGENT = bilingual({
	nav: 'دستیار',
	intro: 'به زبان ساده بگویید چه می‌خواهید. دستیار تغییرها را پیشنهاد می‌دهد و تا شما تأیید نکنید چیزی منتشر نمی‌شود.',
	send: 'ارسال',
	thinking: 'دستیار در حال نوشتن پاسخ است…',
	message: 'پیام شما',
	messageHint: 'کلید اینتر می‌فرستد؛ شیفت و اینتر با هم، خط تازه می‌سازد.',
	messageHintTouch: 'کلید اینتر خط تازه می‌سازد؛ با دکمهٔ ارسال بفرستید.',
	secondsUnit: 'ثانیه',
	conversation: 'گفت‌وگو',
	you: 'شما',
	assistant: 'پاسخ دستیار',
	newConversation: 'گفت‌وگوی تازه',
	past: 'گفت‌وگوهای قبلی',
	untitled: 'گفت‌وگوی بی‌عنوان',
	retry: 'دوباره',
	noPast: 'هنوز گفت‌وگویی ندارید.',
	pastKept: '۲۰ گفت‌وگوی تازهٔ شما، همراه گفت‌وگوهای بله و ویرایشگر صفحه. هر گفت‌وگو ۹۰ روز نگه داشته می‌شود.',
	emptyTitle: 'از دستیار چه می‌خواهید؟',
	emptyText: 'یکی از این‌ها را امتحان کنید یا درخواست خودتان را بنویسید.',
	preview: 'پیش‌نمایش',
	previewTab: 'باز کردن در زبانهٔ تازه',
	recorded: 'با تأیید شما ثبت شد.',
	seeRecord: 'دیدن آن',
	editRecord: 'ویرایش',
	otherFields: 'بقیهٔ فیلدها',
	savedEdit: 'آنچه نوشتید ذخیره شد.',
	oldWaits: 'پیشنهاد قبلی هنوز در انتظار است؛ آن را رد کنید:',
	recordChanged: 'این مورد پس از پیشنهاد عوض شده است. این شکل امروز آن است؛ چیزی رونویسی نشد.',
	refused: 'رد شد و چیزی عوض نشد. اگر چیزی باید فرق کند، بنویسید.',
	whoApproves: 'تأیید این پیشنهاد با مدیر اصلی سایت است.',
	notWaiting: 'این پیشنهاد در فهرست انتظار نیست.',
	notShown: 'این پیشنهاد اینجا نشان داده نشد.',
	approve: 'تأیید و انتشار',
	reject: 'رد',
	before: 'پیش از این',
	after: 'پیشنهاد',
	added: 'افزوده',
	removed: 'حذف‌شده',
	moved: 'جابه‌جاشده',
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
	otherOps: 'کارهای دیگری که پیش‌نمایش ندارند',
	newPiece: 'قطعهٔ تازه',
	version: 'نسخهٔ',
	toVersion: 'به',
	viewLabel: 'نمای پاسخ',
	viewShow: 'نمایش نما',
	viewOlder: 'این نما هر بار که باز شود، با دادهٔ همان لحظه کشیده می‌شود.',
	viewNow: 'عددها همین حالا از داده‌های شما خوانده شده‌اند؛ دستیار آن‌ها را ندیده و ننوشته است.',
	viewFailed: 'این نما را نمی‌شود نشان داد.',
	viewEmptyTitle: 'هنوز داده‌ای برای این نما نیست',
	viewEmptyText: 'وقتی داده‌ای ثبت شود، همین‌جا دیده می‌شود.',
	attach: 'پیوست تصویر',
	attachNotice: 'تصویر همان‌طور که هست برای مدل آنلاین فرستاده می‌شود؛ نوشته‌های داخل آن پوشانده نمی‌شود.',
	attaching: 'در حال بارگذاری تصویر…',
	detach: 'برداشتن تصویر',
	attached: 'تصویر پیوست شد'
} as const, EN_AGENT);

/** Example requests offered while the conversation is empty. */
export const AGENT_EXAMPLES = bilingual([
	'یک صفحهٔ «دربارهٔ ما» با معرفی کوتاه کسب‌وکار بساز.',
	'عنوان صفحهٔ اصلی را گرم‌تر و کوتاه‌تر کن.',
	'سه پرسش متداول دربارهٔ ساعت کاری و شیوهٔ تماس پیشنهاد بده.'
], EN_AGENT_EXAMPLES);

/** The accessible name of an example button. */
export const useExampleLabel = bilingual((t: string) => `نوشتن این درخواست: ${t}`, EN_useExampleLabel);

/** The accessible name of the second and later views of a conversation (the first is `AGENT.viewLabel`). */
export const viewNth = bilingual((n: number) => `نمای پاسخ ${n.toLocaleString('fa-IR')}`, EN_viewNth);

/** A half-way stop: the answer is unfinished, and what the wallet took when that is known. */
export const stoppedReply = bilingual((charged?: number) => {
	const cost =
		charged === undefined
			? 'مبلغ کم‌شده از کیف پول را اینجا نمی‌توان گفت؛ آن را در صفحهٔ کیف پول ببینید.'
			: charged === 0
				? 'برای این پیام چیزی از کیف پول کم نشد.'
				: `برای این پیام ${rial(charged)} از کیف پول کم شد.`;
	return `دستیار وسط کار متوقف شد و پاسخ شما کامل نشد. ${cost} پس از راه‌اندازی دوباره، پیامتان را دوباره بفرستید.`;
}, EN_stoppedReply);
