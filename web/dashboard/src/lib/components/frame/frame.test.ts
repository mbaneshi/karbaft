import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/site', () => ({ version: vi.fn() }));

import Breadcrumbs from './Breadcrumbs.svelte';
import ModeToggle from './ModeToggle.svelte';
import SideNav from './SideNav.svelte';
import VersionIndicator from './VersionIndicator.svelte';
import { colorMode, MODE_KEY } from '../mode.svelte';
import { RAIL_KEY, navSections } from './navSections.svelte';
import { version } from '$lib/api/site';
import { GUIDES } from '$lib/messages/guides';

describe('SideNav', () => {
	it('links every entry under the base and marks the current one', async () => {
		const onnavigate = vi.fn();
		render(SideNav, {
			items: [
				{ label: 'وبلاگ', href: '/e/post', order: 20, icon: 'table', section: 'content' },
				{ label: 'حساب کاربری', href: '/account', order: 80 }
			],
			path: '/e/post/12',
			base: '/admin',
			label: 'منو',
			onnavigate
		});
		const posts = screen.getByRole('link', { name: 'وبلاگ' });
		expect(posts).toHaveAttribute('href', '/admin/e/post');
		expect(posts).toHaveAttribute('aria-current', 'page');
		expect(screen.getByRole('link', { name: 'حساب کاربری', hidden: true })).not.toHaveAttribute('aria-current');
		await fireEvent.click(posts);
		expect(onnavigate).toHaveBeenCalled();
	});

	it('describes each entry in one line to screen readers (#177)', () => {
		render(SideNav, {
			items: [
				{ label: 'کسب‌وکارها', href: '/e/crm_business', order: 20, section: 'audience' },
				{ label: 'بی‌راهنما', href: '/nowhere', order: 21, section: 'audience' }
			],
			path: '/e/crm_business',
			base: '/admin',
			label: 'منو'
		});
		const link = screen.getByRole('link', { name: 'کسب‌وکارها' });
		expect(link).toHaveAccessibleDescription(GUIDES['/e/crm_business'].why);
		// the tooltip on hover and focus is checked in the browser (e2e/frame.spec.ts)
		expect(screen.getByRole('link', { name: 'بی‌راهنما' })).not.toHaveAttribute('aria-describedby');
	});
});

describe('SideNav sections', () => {
	const items = [
		{ label: 'وبلاگ', href: '/e/post', order: 20, section: 'content' as const },
		{ label: 'کیف پول', href: '/wallet', order: 70, section: 'money' as const }
	];

	beforeEach(() => {
		localStorage.clear();
		navSections.reload();
	});

	it('is flat: a row a section, and the screens of the current one under its name', () => {
		const more = [...items, { label: 'صفحه‌ها', href: '/e/page', order: 21, section: 'content' as const }, { label: 'مصرف', href: '/usage', order: 71, section: 'money' as const }];
		render(SideNav, { items: more, path: '/wallet', base: '/admin', label: 'منو' });
		// nothing to open or close
		expect(screen.queryAllByRole('button')).toEqual([]);
		expect(screen.getAllByRole('link').map((a) => [a.textContent?.trim(), a.getAttribute('href')])).toEqual([
			['نوشته‌ها و صفحه‌ها', '/admin/e/post'],
			['کیف پول', '/admin/wallet'],
			['مصرف', '/admin/usage']
		]);
		const money = screen.getByRole('list', { name: 'درآمد و هزینه' });
		expect(within(money).getByRole('link', { name: 'کیف پول' })).toHaveAttribute('aria-current', 'page');
	});

	it('a section with one screen is that screen', () => {
		render(SideNav, { items, path: '/wallet', base: '/admin', label: 'منو' });
		expect(screen.getAllByRole('link').map((a) => a.textContent?.trim())).toEqual(['وبلاگ', 'کیف پول']);
	});

	it('a section shown as one row says what waits inside it', () => {
		const load = vi.fn();
		const shop = [
			{ label: 'سفارش‌ها', href: '/shop/orders', order: 33, section: 'shop' as const, count: { value: () => 3, load, label: (n: string) => `${n} سفارش تازه` } },
			{ label: 'کالاها', href: '/shop', order: 34, section: 'shop' as const }
		];
		render(SideNav, { items: [...items, ...shop], path: '/wallet', base: '/admin', label: 'منو' });
		expect(screen.getByRole('link', { name: 'فروشگاه ۳ سفارش تازه' })).toHaveAttribute('href', '/admin/shop/orders');
		expect(load).toHaveBeenCalled();
	});

	it('as a rail, shows every entry by its icon and keeps the name accessible (note 66)', () => {
		render(SideNav, { items, path: '/wallet', base: '/admin', label: 'منو', rail: true });
		expect(screen.queryByRole('button', { name: 'نوشته‌ها و صفحه‌ها' })).toBeNull();
		expect(screen.getByRole('link', { name: 'وبلاگ' })).toHaveAttribute('href', '/admin/e/post');
		expect(screen.getByRole('link', { name: 'کیف پول' })).toHaveAttribute('aria-current', 'page');
		expect(screen.getByText('وبلاگ')).toHaveClass('kit-visually-hidden');
	});

	it('lists the rarely used screens last in their section (#366), and marks only the deepest entry', () => {
		const booking = [
			{ label: 'منابع', href: '/e/resource_unit', order: 21, section: 'booking' as const, advanced: true },
			{ label: 'نوبت‌ها', href: '/appointments', order: 22, section: 'booking' as const },
			{ label: 'تنظیمات نوبت‌دهی', href: '/appointments/settings', order: 27, section: 'booking' as const, advanced: true }
		];
		const { unmount } = render(SideNav, { items: booking, path: '/appointments/settings', base: '/admin', label: 'منو' });
		expect(screen.getAllByRole('link').map((a) => a.textContent?.trim())).toEqual(['نوبت‌ها', 'منابع', 'تنظیمات نوبت‌دهی']);
		expect(screen.getByRole('link', { name: 'تنظیمات نوبت‌دهی' })).toHaveAttribute('aria-current', 'page');
		expect(screen.getByRole('link', { name: 'نوبت‌ها' })).not.toHaveAttribute('aria-current');
		unmount();
		// from another section, its row goes to its first everyday screen
		render(SideNav, { items: [...items, ...booking], path: '/wallet', base: '/admin', label: 'منو' });
		expect(screen.getByRole('link', { name: 'نوبت‌دهی' })).toHaveAttribute('href', '/admin/appointments');
	});

	it('remembers the rail choice', () => {
		navSections.setRail(true);
		expect(localStorage.getItem(RAIL_KEY)).toBe('1');
		navSections.reload();
		expect(navSections.rail).toBe(true);
		navSections.setRail(false);
		expect(localStorage.getItem(RAIL_KEY)).toBe('0');
	});
});

describe('Breadcrumbs', () => {
	it('links the trail and marks the last step as the page', () => {
		render(Breadcrumbs, { items: [{ label: 'سایت', href: '/admin/' }, { label: 'کیف پول' }] });
		expect(screen.getByRole('navigation', { name: 'مسیر صفحه' })).toBeInTheDocument();
		expect(screen.getByRole('link', { name: 'سایت' })).toHaveAttribute('href', '/admin/');
		expect(screen.getByText('کیف پول')).toHaveAttribute('aria-current', 'page');
	});

	it('one step is the page itself, and is not repeated over its title', () => {
		render(Breadcrumbs, { items: [{ label: 'سایت', href: '/admin/' }] });
		expect(screen.queryByRole('navigation')).toBeNull();
	});
});

describe('colour mode', () => {
	beforeEach(() => {
		localStorage.clear();
		delete document.documentElement.dataset.mode;
	});

	it('starts light without a stored choice, toggles, stores and applies', async () => {
		colorMode.init();
		expect(document.documentElement.dataset.mode).toBe('light');
		render(ModeToggle);
		await fireEvent.click(screen.getByRole('button', { name: 'حالت تیره' }));
		expect(document.documentElement.dataset.mode).toBe('dark');
		expect(localStorage.getItem(MODE_KEY)).toBe('dark');
		expect(screen.getByRole('button', { name: 'حالت روشن' })).toBeInTheDocument();
	});

	it('restores the stored choice', () => {
		localStorage.setItem(MODE_KEY, 'dark');
		colorMode.init();
		expect(colorMode.current).toBe('dark');
		expect(document.documentElement.dataset.mode).toBe('dark');
	});
});

describe('VersionIndicator', () => {
	it('shows the running version in Persian digits', async () => {
		vi.mocked(version).mockResolvedValueOnce({ version: '0.9.1', build: 'abc' });
		render(VersionIndicator);
		expect(await screen.findByText('۰.۹.۱')).toBeInTheDocument();
	});

	it('says so when the version cannot be read', async () => {
		vi.mocked(version).mockRejectedValueOnce(new Error('x'));
		render(VersionIndicator);
		await waitFor(() => expect(screen.getByText('نسخهٔ نامعلوم')).toBeInTheDocument());
	});
});
