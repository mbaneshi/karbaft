import { bilingual } from '$lib/i18n';
import { GUIDE as EN_GUIDE } from './en/guide';
import { GUIDE as PT_GUIDE } from './pt/guide';

/** Copy for the guide: plain-language lessons for the site's owner (#202). */
export const GUIDE = bilingual({
	nav: 'راهنما',
	title: 'راهنما',
	description: 'چیزهایی که خوب است دربارهٔ سایتتان بدانید. هر کدام دو دقیقه.',
	yours: 'کار شما',
	ours: (brand: string) => (brand ? `کار ${brand}` : 'کار ما'),
	words: 'واژه‌هایی که می‌شنوید',
	steps: 'قدم‌ها',
	goTo: (label: string) => `برو به ${label}`,
	notFound: 'این درس پیدا نشد',
	back: 'بازگشت به راهنما',
	whatIsThis: 'این چیست؟',
	helpLabel: 'راهنما:',
	hintLabel: (short: string) => `راهنما: ${short}`,
	currentAddress: 'نشانی فعلی سایت شما:'
}, EN_GUIDE, PT_GUIDE);
