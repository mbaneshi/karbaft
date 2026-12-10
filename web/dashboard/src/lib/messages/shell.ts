/** Copy for the dashboard frame (menu, account actions). */
export const SHELL = {
	menu: 'منوی اصلی',
	signOut: 'خروج',
	/** The desktop sidebar's icon-only rail toggle (polish note 66). */
	collapse: 'جمع کردن منو',
	expand: 'گسترش منو',
	/** Menu section headings (polish note 26); entries name their section in their own `menu.ts`. */
	sections: {
		site: 'سایت',
		content: 'محتوا',
		assistant: 'دستیار',
		audience: 'مشتریان و بازدید',
		money: 'پول و پرداخت',
		system: 'مدیریت'
	}
} as const;
