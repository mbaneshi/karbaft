/** Copy for Daftar, the data dashboard (issue #89; spec 2026-12-08 Part 4). */
import { faDigits } from '$lib/components/digits';

export const DAFTAR = {
	nav: 'دفتر داده‌ها',
	title: 'دفتر داده‌ها',
	intro: 'همهٔ جدول‌های پایگاه دادهٔ این سایت. دادهٔ شخصی پوشیده است و نمایش یا خروجی آن ثبت می‌شود.',
	findTable: 'پیدا کردن جدول',
	noTables: 'جدولی با این نام پیدا نشد.',
	classes: {
		entity: 'دادهٔ کسب‌وکار',
		infrastructure: 'زیرساخت',
		personal: 'دادهٔ شخصی'
	} as Record<string, string>,
	classHints: {
		entity: 'از راه همان دستورهای سامانه ویرایش می‌شود.',
		infrastructure: 'فقط خواندنی.',
		personal: 'فقط خواندنی؛ ستون‌ها پوشیده‌اند.'
	} as Record<string, string>,
	rows: (n: number | null) => (n === null ? 'تعداد نامعلوم' : `${faDigits(n.toLocaleString('fa-IR'))} ردیف`),
	editable: 'قابل ویرایش',
	readOnly: 'فقط خواندنی',
	ownerScreen: 'ویرایش در صفحهٔ خودش',
	back: 'همهٔ جدول‌ها',
	export: 'خروجی CSV',
	exporting: 'در حال ساختن خروجی',
	exported: 'فایل خروجی آماده شد و این کار ثبت شد.',
	exportHint: 'خروجی همان ستون‌ها، پالایه‌ها و جست‌وجوی فعلی را دارد و دادهٔ شخصی در آن نمایان است.',
	tableNotFound: 'این جدول پیدا نشد.',
	query: {
		nav: 'پرس‌وجو',
		title: 'پرس‌وجوی فقط‌خواندنی',
		intro:
			'فقط SELECT، WITH و EXPLAIN. بیشترین زمان ۲ ثانیه و بیشترین ۱٬۰۰۰ ردیف. دادهٔ شخصی این‌جا پوشیده نیست؛ متن هر پرس‌وجو بدون مقدارها ثبت می‌شود.',
		sql: 'متن پرس‌وجو',
		sqlHint: 'با Ctrl+Enter هم اجرا می‌شود.',
		run: 'اجرا',
		results: 'نتیجهٔ پرس‌وجو',
		summary: (rows: number, ms: number) => `${faDigits(rows.toLocaleString('fa-IR'))} ردیف در ${faDigits(ms.toLocaleString('fa-IR'))} میلی‌ثانیه`,
		truncated: 'نتیجه بیش از ۱٬۰۰۰ ردیف بود و فقط ۱٬۰۰۰ ردیف اول آمده است.',
		event: (seq: number) => `ثبت‌شده در رویداد شمارهٔ ${faDigits(seq)}`,
		empty: 'متن پرس‌وجو خالی است.',
		noRows: 'پرس‌وجو ردیفی برنگرداند.'
	},
	forbidden: 'دسترسی ندارید',
	forbiddenText: 'این بخش فقط برای کسی است که اجازه‌اش را دارد.'
};

/** Persian copy for Daftar's problem codes (merged by `problemMessage`). */
export const PROBLEMS: Record<string, string> = {
	'data.table_not_found': 'این جدول پیدا نشد.',
	'data.row_not_found': 'این ردیف پیدا نشد؛ شاید حذف شده باشد.',
	'data.forbidden': 'اجازهٔ دیدن این داده را ندارید.',
	'data.query_rejected': 'فقط یک پرس‌وجوی خواندنی (SELECT، WITH یا EXPLAIN) پذیرفته می‌شود.',
	'data.query_timeout': 'پرس‌وجو بیش از ۲ ثانیه طول کشید و متوقف شد. آن را محدودتر کنید.',
	'data.query_failed': 'پرس‌وجو اجرا نشد. نام جدول‌ها و ستون‌ها را بررسی کنید.'
};
