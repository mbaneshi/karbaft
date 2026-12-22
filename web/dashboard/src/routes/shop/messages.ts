import { bilingual } from '$lib/i18n';
import { SHOP as EN_SHOP } from '$lib/messages/en/shop';

/** Copy for the shop screens (plain words; numbers arrive already in Persian digits). */
export const SHOP = bilingual({
	products: 'کالاها',
	categories: 'دسته‌های کالا',
	requests: 'درخواست‌های خرید',
	off: 'فروشگاه برای این سایت روشن نیست.',

	newProduct: 'کالای تازه',
	firstProduct: 'اولین کالا را اضافه کنید',
	newCategory: 'دستهٔ تازه',
	firstCategory: 'اولین دسته را بسازید',

	search: 'جست‌وجوی کالا',
	searchHint: 'نام یا کد کالا را بنویسید.',
	category: 'دسته',
	allCategories: 'همهٔ دسته‌ها',
	list: 'فهرست کالاها',
	count: (n: string) => `${n} کالا`,
	countOf: (shown: string, all: string) => `${shown} از ${all} کالا`,
	capped: (n: string) => `فقط محصولات بارگذاری‌شده (${n} کالای تازه‌تر) این‌جاست؛ دسته هم فقط همین‌ها را نشان می‌دهد. برای پیدا کردن بقیه، نام یا کدشان را جست‌وجو کنید.`,

	inStock: 'موجود',
	outOfStock: 'ناموجود',
	noCategory: 'بدون دسته',

	emptyTitle: 'هنوز کالایی ندارید',
	emptyText: 'کالا را با نام، عکس و قیمت اضافه کنید. تا «منتشر شود» را روشن نکنید، در سایت دیده نمی‌شود.',
	needCategoryTitle: 'اول یک دسته بسازید',
	needCategoryText: 'هر کالا در یک دسته است؛ مثلاً «قاب گوشی». دسته را بسازید، بعد کالاهایش را اضافه کنید.',
	noMatchTitle: 'کالایی با این مشخصات پیدا نشد',
	noMatchText: 'عبارت دیگری را امتحان کنید یا دستهٔ دیگری را انتخاب کنید.',
	clearFilters: 'نمایش همهٔ کالاها',

	colName: 'نام دسته',
	colAttributes: 'ویژگی‌ها',
	attributes: (n: string) => `${n} ویژگی`,
	noAttributes: 'بدون ویژگی',
	categoriesEmptyTitle: 'هنوز دسته‌ای نساخته‌اید',
	categoriesEmptyText: 'مثلاً «قاب گوشی» یا «شارژر». کالاها را بعد در همین دسته‌ها می‌گذارید.',

	colWho: 'نام',
	colProduct: 'کالا',
	colMessage: 'پیام',
	colStatus: 'وضعیت',
	colChanged: 'آخرین تغییر',
	colActions: 'کارها',
	openRequest: (name: string) => `باز کردن درخواست «${name}»`,
	editCategory: (name: string) => `ویرایش «${name}»`,
	requestsEmptyTitle: 'هنوز درخواستی نرسیده است',
	requestsEmptyText: 'وقتی بازدیدکننده‌ای فرم خرید یک کالا را پر کند، درخواستش این‌جا می‌آید.',

	newTitle: { shop_product: 'کالای تازه', shop_category: 'دستهٔ تازه', shop_request: 'درخواست خرید تازه' } as Record<string, string>,
	back: (plural: string) => `بازگشت به ${plural}`,
	notFound: 'این مورد پیدا نشد.'
}, EN_SHOP);
