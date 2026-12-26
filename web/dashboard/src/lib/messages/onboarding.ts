import type { StepKey } from '$lib/api/onboarding';
import { HOWTO, LESSONS } from '$lib/lessons';

import { bilingual } from '$lib/i18n';
import { ONBOARDING as EN_ONBOARDING } from './en/onboarding';
import { ONBOARDING as PT_ONBOARDING } from './pt/onboarding';

/** «الف، ب و ج» from the lessons' short names, in the guide's order. */
const shorts = LESSONS.filter((l) => !HOWTO.includes(l)).map((l) => l.short);
const guideList = `${shorts.slice(0, -1).join('، ')} و ${shorts[shorts.length - 1]}`;

/** Copy for the owner's first-run checklist (#202). */
export const ONBOARDING = bilingual({
	title: 'شروع کار با سایت شما',
	progress: (n: string, total: string) => `${n} از ${total} انجام شد`,
	steps: {
		name: 'نام و شعار سایت را بنویسید',
		contact: 'راه‌های تماس را در سایت بگذارید (بخش «نشانی و تماس» با تلفن یا نشانی)',
		logo: 'نشان (لوگو) خودتان را بگذارید',
		privacy: 'متن حریم خصوصی را بخوانید و منتشر کنید',
		bale: 'گفتگوی بله را وصل کنید تا درخواست‌ها به شما برسد',
		alerts: 'اعلان‌ها را تنظیم کنید تا درخواست‌ها به شما برسد',
		phone: 'شماره موبایلتان را ثبت کنید تا بدون رمز عبور، با کد پیامکی وارد شوید',
		first_product: 'اولین محصولتان را اضافه کنید',
		first_post: 'اولین نوشتهٔ وبلاگ را منتشر کنید',
		sample_text: 'متن‌های نمونه را عوض کنید و آنچه دربارهٔ کارتان نوشته شده بخوانید',
		booking_hours: 'ساعت‌ها و نام‌های نوبت‌دهی را بررسی کنید',
		permit: 'پیش از دادن نشانی سایت به کسی: شمارهٔ نظام پزشکی و مجوز تبلیغات نظام پزشکی (با کد QR) لازم است',
		food_facts: 'روی سایت بنویسید: کدام غذاها بدون گوشت‌اند، بیرون‌بر در چه ظرفی است و سر میز کارت‌خوان دارید یا نه',
		craft_facts: 'روی سایت بنویسید: بازدید از کارگاه ممکن است یا نه، و چطور',
		delivery: 'برای گرفتن سفارش، روش ارسال و روش پرداخت را تعیین کنید'
	} as Record<StepKey, string>,
	guide: `راهنمای ساده: ${guideList}`,
	/** A settings screen among the places that hold sample text, by its `href`. */
	settingsPlaces: { '/settings/site': 'تنظیمات سایت', '/settings/chrome': 'سربرگ و پانویس' } as Record<string, string>,
	doIt: 'انجام',
	skip: 'لازم ندارم',
	later: 'بعداً',
	finished: 'همهٔ گام‌های شروع انجام شد. سایت شما آماده است.',
	/** A step whose content a pack seeded, or a privacy text not confirmed yet (#365). */
	sample: 'نمونه؛ بررسی کنید',
	review: 'بررسی و ویرایش',
	keep: 'همین بماند',
	/** The privacy text is a promise in the owner's name: the word says they read it. */
	keepBooking: 'درست است',
	keepPermit: 'مجوز را گرفتم و در سایت گذاشتم',
	keepFacts: 'نوشتم',
	keepPrivacy: 'خواندم؛ همین بماند',
	keepFailed: 'ثبت نشد؛ دوباره امتحان کنید.',
	/** Read out for a closed step; the tick alone would be colour and shape only. */
	closed: 'انجام شده',
	open: 'انجام نشده'
}, EN_ONBOARDING, PT_ONBOARDING);
