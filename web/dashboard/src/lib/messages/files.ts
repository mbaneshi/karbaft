import { bilingual, LOCALE, resolve } from '$lib/i18n';
import { FILES as EN_FILES, PROBLEMS as EN_PROBLEMS, TYPE_NAMES as EN_TYPE_NAMES, FAMILY as EN_FAMILY, UNITS as EN_UNITS } from './en/files';

/** Copy for the Files screen (#90). */
export const FILES = bilingual({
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
	owner: 'متعلق به',
	siteOwner: 'خود سایت (بارگذاری از پیشخوان)',
	userOwner: (id: string) => `یکی از کاربران سایت (${id})`,
	userFile: 'فایل کاربر',
	actions: (name: string) => `کارهای «${name}»`,
	preview: 'پیش‌نمایش',
	previewOf: (name: string) => `پیش‌نمایش «${name}»`,
	noPreview: 'برای این نوع فایل پیش‌نمایشی نیست؛ برای دیدنش آن را دانلود کنید.',
	size: 'اندازه',
	type: 'نوع',
	created: 'بارگذاری',
	expires: 'حذف خودکار',
	media: 'تصویر سایت',
	mediaHint: 'روی سایت نشان داده می‌شود (مثلاً نشان یا تصویر صفحه).',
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
}, EN_FILES);

/** Plain Persian names for common file types. */
const TYPE_NAMES: Record<string, string> = bilingual({
	'image/png': 'تصویر PNG',
	'image/jpeg': 'تصویر JPEG',
	'image/webp': 'تصویر WebP',
	'image/gif': 'تصویر GIF',
	'image/svg+xml': 'تصویر SVG',
	'image/avif': 'تصویر AVIF',
	'image/heic': 'تصویر HEIC',
	'application/pdf': 'سند PDF',
	'text/plain': 'متن ساده',
	'text/csv': 'جدول CSV',
	'text/html': 'صفحهٔ HTML',
	'application/json': 'دادهٔ JSON',
	'application/zip': 'فایل فشردهٔ ZIP',
	'application/x-zip-compressed': 'فایل فشردهٔ ZIP',
	'application/x-rar-compressed': 'فایل فشردهٔ RAR',
	'application/vnd.rar': 'فایل فشردهٔ RAR',
	'application/x-7z-compressed': 'فایل فشردهٔ 7Z',
	'application/msword': 'سند Word',
	'application/vnd.openxmlformats-officedocument.wordprocessingml.document': 'سند Word',
	'application/vnd.ms-excel': 'جدول Excel',
	'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet': 'جدول Excel',
	'application/vnd.ms-powerpoint': 'ارائهٔ PowerPoint',
	'application/vnd.openxmlformats-officedocument.presentationml.presentation': 'ارائهٔ PowerPoint',
	'application/octet-stream': 'فایل'
}, EN_TYPE_NAMES);

const FAMILY: Record<string, string> = bilingual({ image: 'تصویر', video: 'ویدیو', audio: 'صدا', text: 'متن' }, EN_FAMILY);

/** A content type in plain words: «image/png» → «تصویر PNG», «video/mp4» → «ویدیو MP4». */
export function typeName(contentType: string): string {
	const ct = contentType.split(';')[0].trim().toLowerCase();
	if (TYPE_NAMES[ct]) return TYPE_NAMES[ct];
	const [family, sub = ''] = ct.split('/');
	const short = sub.replace(/^(x-|vnd\.)/, '').split(/[.+-]/)[0].toUpperCase();
	const label = (word: string) => (short ? resolve(LOCALE, `${word} ${short}`, `${short} ${word.toLowerCase()}`) : word);
	if (FAMILY[family]) return label(FAMILY[family]);
	return label(resolve(LOCALE, 'فایل', 'File'));
}

/** Raster images the server can preview (the same list as the storage capability). */
export const PREVIEWABLE = ['image/jpeg', 'image/png', 'image/webp', 'image/gif'];

/** Persian copy for storage problem codes. */
export const PROBLEMS: Record<string, string> = bilingual({
	'storage.quota_exceeded': 'فضای ذخیره‌سازی پر است.',
	'storage.too_large': 'فایل بزرگ‌تر از حد مجاز است.',
	'storage.invalid': 'این فایل پذیرفته نشد.',
	'storage.not_public_type': 'این نوع فایل را نمی‌توان منتشر کرد. تصویر، PDF، ویدیوی MP4 یا WebM و صدای MP3، M4A یا OGG پذیرفته می‌شود.',
	'storage.type_mismatch': 'محتوای این فایل با نوعش نمی‌خواند. فایل را از برنامهٔ اصلی دوباره خروجی بگیرید.',
	'storage.has_location': 'این ویدیو مکان ضبط را در خود دارد و نمی‌توانیم آن را برداریم. ویدیو را بدون مکان خروجی بگیرید و دوباره بارگذاری کنید.',
	'storage.not_found': 'فایل پیدا نشد.',
	'storage.link_gone': 'پیوند منقضی شده یا سقف دانلودش پر شده است.',
	'storage.unavailable': 'فضای ذخیره‌سازی در دسترس نیست؛ کمی بعد دوباره امتحان کنید.'
}, EN_PROBLEMS);

const UNITS = bilingual(['بایت', 'کیلوبایت', 'مگابایت', 'گیگابایت', 'ترابایت'], EN_UNITS);

/** A byte count in Persian digits, e.g. «۱٫۵ مگابایت». */
export function bytes(n: number): string {
	let v = n;
	let u = 0;
	while (v >= 1024 && u < UNITS.length - 1) {
		v /= 1024;
		u++;
	}
	const digits = u === 0 || v >= 100 ? 0 : 1;
	return `${v.toLocaleString(resolve(LOCALE, 'fa-IR', 'en-US'), { maximumFractionDigits: digits })} ${UNITS[u]}`;
}
