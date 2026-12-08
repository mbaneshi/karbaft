/** Copy for the Usage (wallet) page. */
export const USAGE = {
	nav: 'مصرف',
	title: 'مصرف و کیف پول',
	freeMode: 'کیف پول هنوز فعال نشده است؛ مصرف ثبت می‌شود اما هزینه‌ای کم نمی‌شود.',
	balance: 'موجودی',
	held: 'رزروشده',
	available: 'قابل استفاده',
	holdsTitle: 'رزروهای باز',
	totalsTitle: 'مصرف به تفکیک قابلیت',
	ledgerTitle: 'گردش حساب',
	capability: 'قابلیت',
	spent: 'هزینه',
	uses: 'دفعات',
	quantity: 'مقدار',
	amount: 'مبلغ',
	kind: 'نوع',
	at: 'زمان',
	expires: 'پایان مهلت',
	note: 'توضیح',
	empty: 'موردی نیست.',
	more: 'بیشتر',
	/** Used until `/v1/site/info` names the operator: "the service provider". */
	operatorFallback: 'ارائه‌دهندهٔ سرویس',
	pricesTitle: 'تعرفه‌ها',
	/** `operator` comes from `/v1/site/info` (S2): the engine never names one itself. */
	pricesHint: (operator: string) => `تعرفه‌ها را ${operator} تعیین می‌کند و از این‌جا تغییر نمی‌کنند.`,
	holdPerCall: 'رزرو هر درخواست هوش مصنوعی',
	minCharge: 'کمترین هزینهٔ هر درخواست بدون گزارش مصرف',
	markup: 'افزوده روی هزینهٔ ارائه‌دهنده',
	model: 'مدل',
	per1kIn: 'هر هزار توکن ورودی',
	per1kOut: 'هر هزار توکن خروجی',
	unit: 'واحد',
	perUnit: 'هر واحد',
	kinds: {
		topup: 'شارژ',
		hold: 'رزرو',
		capture: 'برداشت',
		release: 'آزادسازی',
		adjust: 'اصلاح'
	} as Record<string, string>,
	capabilities: {
		ai: 'هوش مصنوعی',
		sms: 'پیامک',
		storage: 'فضای ذخیره‌سازی'
	} as Record<string, string>
};

/** Problem codes of the wallet feature, merged into `problemMessage` by the index. */
export const PROBLEMS: Record<string, string> = {
	'wallet.insufficient_funds': 'اعتبار کیف پول برای این کار کافی نیست. ابتدا کیف پول را شارژ کنید.',
	'payment.unavailable': 'درگاه پرداخت فعلاً در دسترس نیست. کمی بعد دوباره امتحان کنید.',
};
