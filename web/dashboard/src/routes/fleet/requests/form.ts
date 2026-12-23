/**
 * The «ساخت دمو» form's choices and checks (#363): a pack from a list with
 * Persian names, a city from a bundled Persian list (any other city may be
 * typed), a site name suggested from the business name and checked as it is
 * typed, a mobile in the 09xxxxxxxxx form. The server checks everything
 * again; these only save the operator a round trip.
 */

/** The packs `packs/` ships, with their Persian names (the dropdown). */
export const PACKS: { id: string; label: string; about: string }[] = [
	{ id: 'one-page', label: 'یک صفحه با فرم درخواست', about: 'برای هر کسب‌وکار؛ معرفی، خدمات، نشانی و فرم' },
	{ id: 'dental', label: 'دندان‌پزشکی', about: 'مطب و کلینیک، با نوبت‌دهی آنلاین' },
	{ id: 'dental-leads', label: 'دندان‌پزشکی (بدون نوبت‌دهی)', about: 'مطب و کلینیک، با فرم درخواست نوبت' },
	{ id: 'salon', label: 'سالن زیبایی', about: 'آرایشگاه و سالن، با نوبت آرایشگر' },
	{ id: 'restaurant', label: 'رستوران و کافه', about: 'منوی غذا و رزرو میز' },
	{ id: 'mobile-shop', label: 'فروشگاه موبایل', about: 'کالاها، لوازم جانبی و تعمیرات' },
	{ id: 'handicrafts', label: 'صنایع دستی', about: 'کارگاه و فروشگاه دست‌ساخته‌ها' },
	{ id: 'law-office', label: 'دفتر وکالت', about: 'مشاورهٔ حقوقی با نوبت آنلاین' },
	{ id: 'engineering', label: 'دفتر مهندسی و نقشه‌برداری', about: 'نقشه، طراحی و نظارت' },
	{ id: 'professional', label: 'خدمات حرفه‌ای', about: 'دفتر خدماتی عمومی، فرم تماس' }
];

/**
 * The looks each pack offers besides the pack as written (`karb pack
 * directions`): the id, and the label and note the pack gives it. A pack not
 * listed has none. A test keeps this in step with `packs/`.
 */
export const LOOKS: Record<string, { id: string; label: string; about: string }[]> = {
	'one-page': [
		{ id: 'warm', label: 'گرم و صمیمی', about: 'قهوه‌ای و سبز با خط مرکزی؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'bold', label: 'پررنگ', about: 'تیره با تیتر لاله‌زار؛ پرسش‌ها باز و ساعت کاری فشرده.' }
	],
	dental: [
		{ id: 'calm', label: 'آرام و روشن', about: 'آبی ملایم با خط استعداد؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'warm', label: 'گرم و خانوادگی', about: 'رنگ‌های گرم با تیتر لاله‌زار؛ پرسش‌ها باز.' }
	],
	'dental-leads': [
		{ id: 'calm', label: 'آرام و روشن', about: 'آبی ملایم با خط استعداد؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'warm', label: 'گرم و خانوادگی', about: 'رنگ‌های گرم با تیتر لاله‌زار؛ پرسش‌ها باز.' }
	],
	salon: [
		{ id: 'soft', label: 'ملایم و روشن', about: 'صورتی خاکی با خط استعداد؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'bold', label: 'پررنگ و شب', about: 'مشکی و طلایی با تیتر لاله‌زار؛ پرسش‌ها باز.' }
	],
	restaurant: [
		{ id: 'garden', label: 'باغ و سبز', about: 'سبز زیتونی با خط مرکزی؛ آغاز صفحه وسط‌چین و غذاها به‌صورت فهرست.' },
		{ id: 'cafe', label: 'کافه و امروزی', about: 'سرمه‌ای و نارنجی با خط استعداد؛ پرسش‌ها باز.' }
	],
	'mobile-shop': [
		{ id: 'clean', label: 'ساده و روشن', about: 'آبی روشن با خط استعداد؛ گام‌های خرید کنار هم و پرسش‌ها باز.' },
		{ id: 'night', label: 'تیره و پررنگ', about: 'سرمه‌ای تیره و سبز روشن؛ ساعت کاری فشرده.' }
	],
	handicrafts: [
		{ id: 'earth', label: 'خاکی و آرام', about: 'سبز زیتونی و خاکی با خط مرکزی؛ گام‌های خرید کنار هم و پرسش‌ها باز.' },
		{ id: 'azure', label: 'لاجوردی', about: 'لاجوردی و طلایی با تیتر لاله‌زار؛ ساعت کاری فشرده.' }
	],
	'law-office': [
		{ id: 'modern', label: 'امروزی و روشن', about: 'سبز تیره با خط استعداد؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'classic', label: 'رسمی و کلاسیک', about: 'زرشکی و طلایی با خط مرکزی؛ پرسش‌ها باز.' }
	],
	engineering: [
		{ id: 'blueprint', label: 'نقشه‌ای', about: 'آبی نقشه با تیتر پررنگ؛ آغاز صفحهٔ ساده و خدمات به‌صورت فهرست.' },
		{ id: 'earth', label: 'خاکی', about: 'قهوه‌ای و سبز با خط مرکزی؛ آغاز صفحه وسط‌چین و پرسش‌ها باز.' }
	],
	professional: [
		{ id: 'warm', label: 'گرم و صمیمی', about: 'قهوه‌ای و سبز با خط مرکزی؛ آغاز صفحه وسط‌چین و خدمات به‌صورت فهرست.' },
		{ id: 'clear', label: 'روشن و امروزی', about: 'سبزآبی با خط استعداد؛ پرسش‌ها باز.' }
	]
};

/** The looks of one pack; empty when it has none. */
export function looksOf(pack: string): { id: string; label: string; about: string }[] {
	return LOOKS[pack] ?? [];
}

/**
 * What the site shows about the business, each optional. `public_phone` and
 * `public_mobile` are the numbers visitors call: never the owner's own
 * mobile, which only receives the sign-in link.
 */
export const DETAIL_FIELDS = ['public_phone', 'public_mobile', 'address', 'map_link', 'instagram', 'hours', 'tagline'] as const;
export type DetailField = (typeof DETAIL_FIELDS)[number];

/** The longest value of each detail, in characters (the server's and the pack's limits). */
export const DETAIL_MAX: Record<DetailField, number> = {
	public_phone: 20,
	public_mobile: 20,
	address: 200,
	map_link: 300,
	instagram: 100,
	hours: 80,
	tagline: 100
};

/** Whether one detail is in the form the server takes; a blank always is (it is left out). */
export function detailOk(field: DetailField, value: string): boolean {
	const v = value.trim();
	if (!v) return true;
	// eslint-disable-next-line no-control-regex
	if ([...v].length > DETAIL_MAX[field] || /[\u0000-\u001f\u007f-\u009f]/.test(v)) return false;
	switch (field) {
		case 'public_phone':
		case 'public_mobile': {
			const n = asciiDigits(v);
			return n.length >= 4 && /\d/.test(n) && /^[\d+\- ]+$/.test(n);
		}
		case 'map_link':
			return /^https:\/\/[^\s"<>]+$/.test(v);
		case 'instagram':
			return /^[A-Za-z0-9._]{1,30}$/.test(v.replace(/^https:\/\/(www\.)?instagram\.com\//, '').replace(/\/+$/, '').replace(/^@/, ''));
		default:
			return true;
	}
}

/** The details to send: trimmed, the blank ones left out. */
export function detailsToSend(values: Record<DetailField, string>): Partial<Record<DetailField, string>> {
	const out: Partial<Record<DetailField, string>> = {};
	for (const f of DETAIL_FIELDS) if (values[f].trim()) out[f] = values[f].trim();
	return out;
}

/** Never a customer site name (the job runner's `BUILTIN_RESERVED`). */
export const RESERVED = ['www', 'api', 'admin', 'mail', 'smtp', 'imap', 'pop', 'ftp', 'ns1', 'ns2', 'root', 'karb', 'karbaft', 'agent', 'hub', 'control', 'status', 'traefik'];

/** The server's rule (`fleet.site.request`): `^[a-z][a-z0-9-]{2,30}$`. */
export const SITE_RE = /^[a-z][a-z0-9-]{2,30}$/;

const LETTERS: Record<string, string> = {
	ا: 'a', آ: 'a', أ: 'a', إ: 'e', ب: 'b', پ: 'p', ت: 't', ث: 's', ج: 'j', چ: 'ch', ح: 'h', خ: 'kh', د: 'd', ذ: 'z', ر: 'r', ز: 'z', ژ: 'zh',
	س: 's', ش: 'sh', ص: 's', ض: 'z', ط: 't', ظ: 'z', ع: 'a', غ: 'gh', ف: 'f', ق: 'gh', ک: 'k', ك: 'k', گ: 'g', ل: 'l', م: 'm', ن: 'n',
	و: 'v', ه: 'h', ة: 'h', ی: 'i', ي: 'i', ئ: 'i', ء: '', '‌': '-'
};

/** Persian and Arabic-Indic digits to ASCII. */
export function asciiDigits(s: string): string {
	return s.replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x06f0)).replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x0660));
}

/**
 * A site name from a business name: transliterated, lowercase, `a-z0-9-`,
 * words joined by `-`, starting with a letter, at most 31 characters.
 * Empty when nothing usable is left (the operator types one).
 */
export function suggestSite(business: string): string {
	const latin = [...asciiDigits(business.toLowerCase())].map((c) => LETTERS[c] ?? c).join('');
	let s = latin
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^[^a-z]+/, '')
		.replace(/-+/g, '-');
	s = s.slice(0, 31).replace(/-+$/, '');
	return s.length >= 3 ? s : '';
}

export type SiteCheck = 'ok' | 'empty' | 'format' | 'reserved' | 'taken';

/** Whether a site name may be asked for: the server's rule, not reserved, not in use. */
export function checkSite(site: string, taken: Iterable<string>): SiteCheck {
	const s = site.trim();
	if (!s) return 'empty';
	if (!SITE_RE.test(s)) return 'format';
	if (RESERVED.includes(s)) return 'reserved';
	for (const t of taken) if (t === s) return 'taken';
	return 'ok';
}

/** An Iranian mobile in the `09xxxxxxxxx` form (Persian digits, `+98`, spaces and dashes accepted). */
export function normalMobile(input: string): string | null {
	let m = asciiDigits(input).replace(/[\s-]/g, '');
	if (m.startsWith('+98')) m = `0${m.slice(3)}`;
	else if (m.startsWith('0098')) m = `0${m.slice(4)}`;
	else if (/^9\d{9}$/.test(m)) m = `0${m}`;
	return /^09\d{9}$/.test(m) ? m : null;
}

/** A business name with Latin letters and no Persian ones: likely typed in the wrong keyboard layout. */
export function latinOnly(name: string): boolean {
	return /[a-z]/i.test(name) && !/[؀-ۿ]/.test(name);
}

/** Iranian cities in Persian, for the city search (any other may be typed). */
export const CITIES: string[] = [
	'تهران', 'مشهد', 'اصفهان', 'کرج', 'شیراز', 'تبریز', 'قم', 'اهواز', 'کرمانشاه', 'ارومیه', 'رشت', 'زاهدان', 'همدان', 'کرمان', 'یزد',
	'اردبیل', 'بندرعباس', 'اراک', 'اسلام‌شهر', 'زنجان', 'سنندج', 'قزوین', 'خرم‌آباد', 'گرگان', 'ساری', 'شهریار', 'قدس', 'کاشان', 'ملارد',
	'دزفول', 'نیشابور', 'بابل', 'خمینی‌شهر', 'سبزوار', 'گلستان', 'آمل', 'پاکدشت', 'نجف‌آباد', 'بروجرد', 'آبادان', 'قرچک', 'بجنورد',
	'ورامین', 'بوشهر', 'ساوه', 'قائم‌شهر', 'سیرجان', 'خوی', 'بیرجند', 'ایلام', 'شهرکرد', 'یاسوج', 'سمنان', 'بوکان', 'مراغه', 'مهاباد',
	'میاندوآب', 'شاهرود', 'زابل', 'رفسنجان', 'مرودشت', 'شاهین‌شهر', 'ماهشهر', 'کازرون', 'جهرم', 'فسا', 'لار', 'داراب', 'آباده',
	'اقلید', 'نی‌ریز', 'فیروزآباد', 'لامرد', 'گراش', 'استهبان', 'سپیدان', 'صدرا', 'معالی‌آباد', 'بم', 'جیرفت', 'زرند', 'انزلی',
	'لاهیجان', 'لنگرود', 'تنکابن', 'چالوس', 'نوشهر', 'بهشهر', 'گنبد کاووس', 'علی‌آباد کتول', 'بندر ترکمن', 'تربت حیدریه',
	'تربت جام', 'قوچان', 'کاشمر', 'گناباد', 'شیروان', 'اسفراین', 'طبس', 'میبد', 'اردکان', 'ابرکوه', 'مهریز', 'اندیمشک', 'شوشتر',
	'بهبهان', 'ایذه', 'مسجدسلیمان', 'خرمشهر', 'رامهرمز', 'شوش', 'الیگودرز', 'دورود', 'کوهدشت', 'نهاوند', 'ملایر', 'تویسرکان',
	'اسدآباد', 'سقز', 'بانه', 'مریوان', 'قروه', 'پیرانشهر', 'سلماس', 'نقده', 'اهر', 'مرند', 'میانه', 'بناب', 'سراب', 'مشگین‌شهر',
	'پارس‌آباد', 'خلخال', 'ابهر', 'خرمدره', 'تاکستان', 'الوند', 'محلات', 'خمین', 'دلیجان', 'تفرش', 'آشتیان', 'گلپایگان', 'خوانسار',
	'نطنز', 'نائین', 'اردستان', 'شهرضا', 'مبارکه', 'فولادشهر', 'زرین‌شهر', 'فلاورجین', 'دهاقان', 'سمیرم', 'بروجن', 'فارسان', 'لردگان',
	'دهدشت', 'گچساران', 'دوگنبدان', 'دهلران', 'مهران', 'ایوان', 'اسلام‌آباد غرب', 'کنگاور', 'سنقر', 'هرسین', 'پاوه', 'جوانرود',
	'قصر شیرین', 'سرپل ذهاب', 'چابهار', 'ایرانشهر', 'سراوان', 'خاش', 'کنارک', 'قشم', 'کیش', 'میناب', 'بندر لنگه', 'حاجی‌آباد',
	'برازجان', 'گناوه', 'کنگان', 'دیلم', 'دامغان', 'گرمسار', 'مهدی‌شهر', 'فیروزکوه', 'دماوند', 'رباط‌کریم', 'شهر ری', 'لواسان', 'هشتگرد',
	'نظرآباد', 'اشتهارد', 'فردیس', 'طالقان'
];

/**
 * The address a demo will have (`https://<site>.<zone>`), or null without a
 * zone or when the site name breaks the server's rule (#415).
 */
export function demoUrl(site: string, zone: string | null): string | null {
	const z = zone?.trim() ?? '';
	if (!z || !SITE_RE.test(site)) return null;
	return `https://${site}.${z}`;
}

/** What the request page fills in from an opportunity's «ساخت دمو» link (#415). */
export function prefillFromQuery(params: URLSearchParams): { business: string; city: string; pack: string; opp: string | null } {
	const pack = params.get('pack') ?? '';
	const opp = params.get('opp') ?? '';
	return {
		business: (params.get('business') ?? '').trim().slice(0, 100),
		city: (params.get('city') ?? '').trim().slice(0, 100),
		pack: PACKS.some((p) => p.id === pack) ? pack : 'professional',
		opp: /^[A-Za-z0-9_-]{1,64}$/.test(opp) ? opp : null
	};
}

/** The short link the founder sends: `<origin>/d/<tag>`. The origin is passed in, so this stays pure. */
export function trackingLink(origin: string, tag: string): string {
	return `${origin.replace(/\/+$/, '')}/d/${tag}`;
}
