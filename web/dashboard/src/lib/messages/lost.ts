import { bilingual } from '$lib/i18n';
import { LOST as EN_LOST } from './en/lost';
import { LOST as PT_LOST } from './pt/lost';

/**
 * A part of the program did not arrive, or an address is not the dashboard's.
 * `app.html` and `error.html` carry `piece` and `load` themselves: they are
 * shown when no file of the program can be counted on (`lost.test.ts` holds
 * them equal).
 */
export const LOST = bilingual(
	{
		piece: 'بخشی از برنامه نرسید و این صفحه باز نشد. صفحه را تازه کنید.',
		load: 'تازه کردن صفحه',
		unknown: 'چنین صفحه‌ای در پیشخوان نیست.',
		home: 'به خانه'
	},
	EN_LOST,
	PT_LOST
);
