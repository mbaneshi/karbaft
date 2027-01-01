import { bilingual } from '$lib/i18n';
import { ENTITIES as EN_ENTITIES } from './en/entities';
import { ENTITIES as PT_ENTITIES } from './pt/entities';

/** Copy for the entity screens: pages, posts, FAQ and every module entity (issue #108). */

/** «صفحه» → «صفحه‌ای», «پرسش» → «پرسشی»: the indefinite form after «هنوز … نساخته‌اید». */
export function indefinite(label: string): string {
	if (/[هة]$/.test(label)) return `${label}‌ای`;
	if (/[اوآ]$/.test(label)) return `${label}یی`;
	return `${label}ی`;
}

/** «صفحه» → «صفحهٔ»: the linking form before an adjective. */
export function linked(label: string): string {
	return /ه$/.test(label) ? `${label}ٔ` : label;
}

export const ENTITIES = bilingual({
	/** Said right after a new service is saved: it has no times until linked. */
	unofferedService: 'هنوز هیچ‌کس این خدمت را انجام نمی‌دهد؛ تا انتخاب نکنید وقتی نشان داده نمی‌شود.',
	chooseWho: 'انتخاب کنید چه کسی انجامش می‌دهد',
	openFull: 'باز کردن کامل',
	unsaved: 'تغییرات ذخیره نشده‌اند.',
	keepEditing: 'ادامهٔ ویرایش',
	discard: 'بستن بدون ذخیره',
	search: 'جست‌وجو',
	searchIn: (plural: string) => `جست‌وجو در ${plural}`,
	searchHint: 'فقط در نام‌ها می‌گردد. «/» برای جست‌وجو، «N» برای مورد تازه.',
	create: (label: string) => `${linked(label)} تازه`,
	newTitle: (label: string) => `${linked(label)} تازه`,
	intro: (plural: string) => `همهٔ ${plural} این سایت.`,
	/** A list subtitle of its own, for types whose plural reads badly in `intro` (polish note 38). */
	intros: {
		post: 'نوشته‌های وبلاگ سایت، تازه‌ترین بالا.',
		fleet_demo: 'سایت‌های نمونهٔ همگانی هر صنف، در نشانی ‎/demo/‎ و کلید صنف.'
	} as Record<string, string>,
	/** The row's edit button: «ویرایش «راهنمای مالیات»». */
	edit: (name: string) => `ویرایش «${name}»`,
	colActions: 'کارها',
	emptyTitle: (label: string) => `هنوز ${indefinite(label)} نساخته‌اید`,
	onlyStatus: (label: string) => `فقط «${label}»`,
	showAll: 'نمایش همه',
	emptyText: 'اولین مورد را بسازید؛ پس از ذخیره، این‌جا فهرست می‌شود.',
	/** The empty list's one button (#177): «اولین کسب‌وکار را اضافه کنید». */
	createFirst: (label: string) => `اولین ${label} را اضافه کنید`,
	noMatch: (q: string) => `نتیجه‌ای برای «${q}» پیدا نشد`,
	noMatchText: 'عبارت دیگری را امتحان کنید یا جست‌وجو را پاک کنید.',
	clearSearch: 'پاک کردن جست‌وجو',
	colTitle: 'عنوان',
	colStatus: 'وضعیت',
	colUpdated: 'آخرین تغییر',
	published: 'منتشرشده',
	draft: 'پیش‌نویس',
	back: (plural: string) => `بازگشت به ${plural}`,
	saved: 'ذخیره شد.',
	created: 'ساخته شد.',
	deleted: 'حذف شد.',
	notSaved: 'ذخیره نشد.',
	notDeleted: 'حذف نشد.',
	history: 'تاریخچه',
	historyIntro: 'اگر چیزی را اشتباه ذخیره کردید، حالت قبلی این‌جاست: «بازگردانی» را بزنید و بعد «ذخیره» را.',
	historyEmpty: 'هنوز نسخهٔ دیگری ثبت نشده است.',
	restore: 'بازگردانی',
	restoreVersion: (n: string, at: string) => `بازگردانی نسخهٔ ${n} از ${at}`,
	restoredNotice: 'این نسخه بازگردانده شد، اما هنوز ذخیره نشده است.',
	version: (n: string) => `نسخهٔ ${n}`,
	/** Who saved a version, when it was not a named person. */
	actors: { system: 'سیستم (خودکار)', agent: 'دستیار', visitor: 'بازدیدکننده', unknown: 'نامشخص' },
	/** «دستیار برای admin»: the assistant acting for a person. */
	agentFor: 'دستیار برای',
	events: { created: 'ساخته شد', updated: 'ویرایش شد', deleted: 'حذف شد' } as Record<string, string>,
	notFound: 'این بخش پیدا نشد.'
}, EN_ENTITIES, PT_ENTITIES);
