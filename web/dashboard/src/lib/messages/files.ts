/** Copy for the Files screen (#90). */
export const FILES = {
	nav: 'فایل‌ها',
	title: 'فایل‌ها',
	intro: 'فایل‌های سایت و کاربرانش. پیوند اشتراک تاریخ انقضا و در صورت نیاز سقف دانلود دارد.',
	upload: 'بارگذاری فایل',
	uploading: (sent: string, total: string) => `در حال بارگذاری: ${sent} از ${total}`,
	uploaded: 'فایل بارگذاری شد.',
	quota: (used: string, max: string) => `${used} از ${max} استفاده شده`,
	quotaLabel: 'فضای استفاده‌شده',
	empty: 'هنوز فایلی نیست.',
	emptyText: 'فایلی را بارگذاری کنید تا این‌جا نشان داده شود.',
	owner: 'مالک',
	siteOwner: 'سایت',
	size: 'اندازه',
	type: 'نوع',
	created: 'بارگذاری',
	expires: 'حذف خودکار',
	media: 'تصویر سایت',
	download: 'دانلود',
	share: 'پیوند اشتراک',
	delete: 'حذف',
	deleteTitle: 'حذف فایل',
	deleteConfirm: (name: string) => `«${name}» و همهٔ پیوندهای اشتراکش حذف می‌شوند.`,
	deleted: 'فایل حذف شد.',
	cancel: 'انصراف',
	shareTitle: 'ساخت پیوند اشتراک',
	shareIntro: 'هر کس پیوند را داشته باشد تا پایان مهلت می‌تواند فایل را دانلود کند.',
	shareHours: 'مهلت',
	shareMax: 'سقف دانلود',
	shareMaxHint: 'خالی بگذارید تا محدودیتی نباشد.',
	shareCreate: 'ساخت پیوند',
	shareReady: 'پیوند ساخته شد. فقط همین یک بار نشان داده می‌شود:',
	copy: 'رونوشت',
	copied: 'پیوند رونوشت شد.',
	sharesTitle: 'پیوندهای این فایل',
	downloads: (n: string, max: string | null) => (max ? `${n} از ${max} دانلود` : `${n} دانلود`),
	revoke: 'لغو پیوند',
	revoked: 'لغوشده',
	expiresAt: 'پایان مهلت',
	hours: {
		'1': 'یک ساعت',
		'24': 'یک روز',
		'168': 'یک هفته',
		'720': 'سی روز'
	} as Record<string, string>,
	more: 'بیشتر',
	uploadFailed: 'بارگذاری کامل نشد. دوباره امتحان کنید.'
};

/** Persian copy for storage problem codes. */
export const PROBLEMS: Record<string, string> = {
	'storage.quota_exceeded': 'فضای ذخیره‌سازی پر است.',
	'storage.too_large': 'فایل بزرگ‌تر از حد مجاز است.',
	'storage.invalid': 'این فایل پذیرفته نشد.',
	'storage.not_found': 'فایل پیدا نشد.',
	'storage.link_gone': 'پیوند منقضی شده یا سقف دانلودش پر شده است.',
	'storage.unavailable': 'فضای ذخیره‌سازی در دسترس نیست؛ کمی بعد دوباره امتحان کنید.'
};

const UNITS = ['بایت', 'کیلوبایت', 'مگابایت', 'گیگابایت', 'ترابایت'];

/** A byte count in Persian digits, e.g. «۱٫۵ مگابایت». */
export function bytes(n: number): string {
	let v = n;
	let u = 0;
	while (v >= 1024 && u < UNITS.length - 1) {
		v /= 1024;
		u++;
	}
	const digits = u === 0 || v >= 100 ? 0 : 1;
	return `${v.toLocaleString('fa-IR', { maximumFractionDigits: digits })} ${UNITS[u]}`;
}
