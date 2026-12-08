import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/site', () => ({ version: vi.fn() }));

import Breadcrumbs from './Breadcrumbs.svelte';
import ModeToggle from './ModeToggle.svelte';
import SideNav from './SideNav.svelte';
import VersionIndicator from './VersionIndicator.svelte';
import { colorMode, MODE_KEY } from '../mode.svelte';
import { version } from '$lib/api/site';

describe('SideNav', () => {
	it('links every entry under the base and marks the current one', async () => {
		const onnavigate = vi.fn();
		render(SideNav, {
			items: [
				{ label: 'نوشته‌ها', href: '/e/post', order: 20, icon: 'table' },
				{ label: 'حساب', href: '/account', order: 80 }
			],
			path: '/e/post/12',
			base: '/admin',
			label: 'منو',
			onnavigate
		});
		const posts = screen.getByRole('link', { name: 'نوشته‌ها' });
		expect(posts).toHaveAttribute('href', '/admin/e/post');
		expect(posts).toHaveAttribute('aria-current', 'page');
		expect(screen.getByRole('link', { name: 'حساب' })).not.toHaveAttribute('aria-current');
		await fireEvent.click(posts);
		expect(onnavigate).toHaveBeenCalled();
	});
});

describe('Breadcrumbs', () => {
	it('links the trail and marks the last step as the page', () => {
		render(Breadcrumbs, { items: [{ label: 'سایت', href: '/admin/' }, { label: 'کیف پول' }] });
		expect(screen.getByRole('navigation', { name: 'مسیر صفحه' })).toBeInTheDocument();
		expect(screen.getByRole('link', { name: 'سایت' })).toHaveAttribute('href', '/admin/');
		expect(screen.getByText('کیف پول')).toHaveAttribute('aria-current', 'page');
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
