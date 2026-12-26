import { bilingual } from '$lib/i18n';
import { EN as EN_SHELL } from './en/shell';
import { PT as PT_SHELL } from './pt/shell';

/** Copy for the dashboard frame (menu, account actions). */
export const SHELL = bilingual({
	menu: 'منوی اصلی',
	signOut: 'خروج',
	/** The desktop sidebar's icon-only rail toggle (polish note 66). */
	collapse: 'جمع کردن منو',
	expand: 'گسترش منو',
	/** Menu section headings (polish note 26); entries name their section in their own `menu.ts`. */
	/** The dashboard home, the site overview: first in the menu, outside the sections. */
	home: 'خانه',
	/** The fold at the end of a menu section holding its rarely used screens (#366). */
	advanced: 'تنظیمات پیشرفته',
	sections: {
		home: 'خانه',
		booking: 'نوبت‌دهی',
		shop: 'فروشگاه',
		site: 'ظاهر سایت',
		content: 'نوشته‌ها و صفحه‌ها',
		assistant: 'دستیار',
		audience: 'مشتری‌ها',
		money: 'درآمد و هزینه',
		control: 'کارگاه کاربافت',
		system: 'تنظیمات و ابزار'
	}
} as const, EN_SHELL, PT_SHELL);
