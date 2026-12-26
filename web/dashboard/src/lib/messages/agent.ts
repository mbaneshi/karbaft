import type { DocumentNote } from '$lib/types';
import { bilingual } from '$lib/i18n';
import { rial } from './format';
import {
	AGENT as EN_AGENT,
	stoppedReply as EN_stoppedReply,
	AGENT_EXAMPLES as EN_AGENT_EXAMPLES,
	attachedName as EN_attachedName,
	attachLimit as EN_attachLimit,
	assistantOff as EN_assistantOff,
	documentNote as EN_documentNote,
	documentTooLarge as EN_documentTooLarge,
	readPages as EN_readPages,
	readStart as EN_readStart,
	useExampleLabel as EN_useExampleLabel,
	viewNth as EN_viewNth
} from './en/agent';
import {
	AGENT as PT_AGENT,
	stoppedReply as PT_stoppedReply,
	AGENT_EXAMPLES as PT_AGENT_EXAMPLES,
	attachedName as PT_attachedName,
	attachLimit as PT_attachLimit,
	assistantOff as PT_assistantOff,
	documentNote as PT_documentNote,
	documentTooLarge as PT_documentTooLarge,
	readPages as PT_readPages,
	readStart as PT_readStart,
	useExampleLabel as PT_useExampleLabel,
	viewNth as PT_viewNth
} from './pt/agent';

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
	fromFile: 'بر پایهٔ یک فایل پیوست',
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
	attach: 'پیوست سند',
	attachNotice: 'متن سند فقط با همین پیام برای دستیار فرستاده می‌شود و در پرسش‌های بعدی دیده نمی‌شود. خود فایل در بخش فایل‌ها می‌ماند.',
	detach: 'برداشتن سند',
	attachNoRoom: 'الان جای کافی برای خواندن فایل نیست. کمی بعد دوباره بفرستید.',
	attachPicture: 'پیوست تصویر',
	pictureNotice: 'تصویر همان‌طور که هست برای مدل آنلاین فرستاده می‌شود؛ نوشته‌های داخل آن پوشانده نمی‌شود. تصویر مثل سند در فایل‌های همین گفتگو می‌ماند؛ تصویرهای پیشین در بخش فایل‌ها مانده‌اند.',
	pictureAttaching: 'در حال بارگذاری تصویر…',
	detachPicture: 'برداشتن تصویر',
	pictureAttached: 'تصویر پیوست شد'
} as const, EN_AGENT, PT_AGENT);

/** Example requests offered while the conversation is empty. */
export const AGENT_EXAMPLES = bilingual([
	'یک صفحهٔ «دربارهٔ ما» با معرفی کوتاه کسب‌وکار بساز.',
	'عنوان صفحهٔ اصلی را گرم‌تر و کوتاه‌تر کن.',
	'سه پرسش متداول دربارهٔ ساعت کاری و شیوهٔ تماس پیشنهاد بده.'
], EN_AGENT_EXAMPLES, PT_AGENT_EXAMPLES);

/** The assistant screen where the assistant does not answer: who can switch it on. */
export const assistantOff = bilingual(
	(owner: boolean, operator: string) =>
		owner
			? `دستیار هنوز برای این سایت روشن نشده است؛ برای روشن کردنش به ${operator || 'ارائه‌دهندهٔ سرویس'} پیام بدهید.`
			: 'دستیار هنوز برای این سایت روشن نشده است؛ از مدیر سایت بپرسید.',
	EN_assistantOff,
	PT_assistantOff
);

/** The accessible name of an example button. */
export const useExampleLabel = bilingual((t: string) => `نوشتن این درخواست: ${t}`, EN_useExampleLabel, PT_useExampleLabel);

/** The accessible name of the second and later views of a conversation (the first is `AGENT.viewLabel`). */
export const viewNth = bilingual((n: number) => `نمای پاسخ ${n.toLocaleString('fa-IR')}`, EN_viewNth, PT_viewNth);

/** Under a message that carried a document. */
export const attachedName = bilingual((name: string) => `سند پیوست: ${name}`, EN_attachedName, PT_attachedName);
/** Bytes as megabytes, rounded down to one place. */
const megabytes = (bytes: number) => Math.floor((bytes / 1048576) * 10) / 10;
const NOTES: Record<DocumentNote, (count: number) => string> = {
	picture_pages: (count) => `${count.toLocaleString('fa-IR')} صفحه عکس بود و خوانده نشد.`,
	picture_text: () => 'نوشته‌های داخل عکس خوانده نمی‌شود.',
	headers_footers: () => 'سرصفحه و پاصفحه خوانده نشد.',
	footnotes: () => 'پانویس‌ها خوانده نشد.',
	comments: () => 'یادداشت‌های کنار متن خوانده نشد.',
	hidden_sheets: () => 'برگه‌های پنهان هم خوانده شد.',
	hidden_rows: () => 'ردیف‌ها یا ستون‌های پنهان هم خوانده شد.'
};
/** What the reader says about a document. */
export const documentNote = bilingual((kind: DocumentNote, count = 0) => NOTES[kind](count), EN_documentNote, PT_documentNote);
/** Said by the attach button, before a file is chosen. */
export const attachLimit = bilingual(
	(bytes: number) => `تا حدود ${megabytes(bytes).toLocaleString('fa-IR')} مگابایت`,
	EN_attachLimit,
	PT_attachLimit
);
/** A file over what can be read now, before it is uploaded. */
export const documentTooLarge = bilingual(
	(bytes: number) => `سند باید کمتر از ${megabytes(bytes).toLocaleString('fa-IR')} مگابایت باشد.`,
	EN_documentTooLarge,
	PT_documentTooLarge
);
/** A paged document that was not read whole. */
export const readPages = bilingual(
	(read: number, total: number) => `فقط صفحه‌های ۱ تا ${read.toLocaleString('fa-IR')} از ${total.toLocaleString('fa-IR')} خوانده شد.`,
	EN_readPages,
	PT_readPages
);
/** A document without pages that was not read whole. */
export const readStart = bilingual(
	(chars: number) => `فقط ابتدای سند خوانده شد (${chars.toLocaleString('fa-IR')} نویسه).`,
	EN_readStart,
	PT_readStart
);

/** A half-way stop: the answer is unfinished, and what the wallet took when that is known. */
export const stoppedReply = bilingual((charged?: number) => {
	const cost =
		charged === undefined
			? 'مبلغ کم‌شده از کیف پول را اینجا نمی‌توان گفت؛ آن را در صفحهٔ کیف پول ببینید.'
			: charged === 0
				? 'برای این پیام چیزی از کیف پول کم نشد.'
				: `برای این پیام ${rial(charged)} از کیف پول کم شد.`;
	return `دستیار وسط کار متوقف شد و پاسخ شما کامل نشد. ${cost} پس از راه‌اندازی دوباره، پیامتان را دوباره بفرستید.`;
}, EN_stoppedReply, PT_stoppedReply);
