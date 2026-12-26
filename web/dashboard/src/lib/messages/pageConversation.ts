import { bilingual } from '$lib/i18n';
import {
	PAGE_CONVERSATION as EN_PAGE_CONVERSATION,
	PAGE_EXAMPLES as EN_PAGE_EXAMPLES
} from './en/pageConversation';
import { PAGE_CONVERSATION as PT_PAGE_CONVERSATION, PAGE_EXAMPLES as PT_PAGE_EXAMPLES } from './pt/pageConversation';

/** Copy for conversation-first page editing (spec 2026-12-20-conversation-first-editor-design.md). */
export const PAGE_CONVERSATION = bilingual({
	ways: 'شیوهٔ ویرایش',
	talk: 'گفت‌وگو',
	form: 'فرم',
	notSetUp: 'دستیار در این سایت راه‌اندازی نشده است. صفحه را از «فرم» ویرایش کنید.',
	aiSettings: 'تنظیمات هوش مصنوعی',
	intro: 'بگویید این صفحه چه تغییری کند. دستیار پیشنهاد می‌دهد، پیش‌نمایش را می‌بینید و تا تأیید نکنید چیزی عوض نمی‌شود.',
	proposal: 'پیشنهاد دستیار',
	proposalHint: 'صفحه پس از تأیید همین‌طور می‌شود.',
	openProposal: 'دیدن پیشنهاد',
	approve: 'تأیید و انتشار',
	reject: 'رد',
	approved: 'تأیید شد؛ فرم و پیش‌نمایش از صفحهٔ ذخیره‌شده بارگذاری شدند.',
	rejected: 'پیشنهاد رد شد.',
	otherPage: 'این پیشنهاد صفحهٔ دیگری را تغییر می‌دهد؛ آن را در صفحهٔ دستیار ببینید.',
	loading: 'در حال کشیدن پیشنهاد…'
} as const, EN_PAGE_CONVERSATION, PT_PAGE_CONVERSATION);

/** Example requests while the page's conversation is empty. */
export const PAGE_EXAMPLES = bilingual([
	'عنوان این صفحه را کوتاه‌تر و گرم‌تر کن.',
	'سه پرسش متداول به پایین این صفحه اضافه کن.',
	'متن معرفی این صفحه را ساده‌تر بنویس.'
], EN_PAGE_EXAMPLES, PT_PAGE_EXAMPLES);
