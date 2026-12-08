/** Copy for the end-users screen (#91). */
export const END_USERS = {
	nav: 'کاربران سایت',
	title: 'کاربران سایت',
	intro:
		'کسانی که در سایت با کد پیامکی وارد شده‌اند. شمارهٔ موبایل برای حفظ حریم خصوصی نشان داده نمی‌شود؛ برای پیدا کردن کسی، شماره‌اش را کامل بنویسید.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} کاربر`,
	table: 'فهرست کاربران سایت',
	search: 'جست‌وجوی شمارهٔ موبایل',
	searchHint: 'شمارهٔ کامل، مثل ۰۹۱۲۱۲۳۴۵۶۷',
	find: 'پیدا کن',
	clear: 'همه',
	notFound: 'کاربری با این شماره نیست.',
	empty: 'هنوز کسی در سایت وارد نشده است.',
	emptyText: 'وقتی کسی با کد پیامکی وارد شود، این‌جا می‌آید.',
	columns: {
		id: 'شناسه',
		phone: 'شمارهٔ موبایل',
		created_at: 'عضو از',
		last_seen_at: 'آخرین ورود',
		sessions: 'ورودهای فعال'
	} as Record<string, string>,
	erase: 'پاک کردن حساب',
	eraseTitle: 'این حساب پاک شود؟',
	eraseText:
		'حساب، ورودهای فعال و هر کد ورود زندهٔ این کاربر پاک می‌شود و برنمی‌گردد. این کار در گزارش رویدادها به نام شما ثبت می‌شود.',
	eraseConfirm: 'پاک شود',
	cancel: 'انصراف',
	erased: 'حساب پاک شد.'
};

export const PROBLEMS: Record<string, string> = {};
