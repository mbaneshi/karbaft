import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

const page = vi.hoisted(() => ({ url: new URL('http://x/admin/e/lead') }));
vi.mock('$app/state', () => ({ page }));
vi.mock('$app/paths', () => ({ base: '/admin' }));

import { GUIDES } from '$lib/messages/guides';
import PageHeader from '../frame/PageHeader.svelte';

describe('page header guide', () => {
	it('shows the guide of the address it is on, and none elsewhere', async () => {
		const first = render(PageHeader, { title: 'سرنخ‌ها' });
		await fireEvent.click(screen.getByRole('button', { name: 'این صفحه چیست؟' }));
		expect(screen.getByText(GUIDES['/e/lead'].why)).toBeTruthy();
		first.unmount();
		page.url = new URL('http://x/admin/e/lead/123');
		render(PageHeader, { title: 'سرنخ' });
		expect(screen.queryByRole('region')).toBeNull();
		expect(screen.queryByRole('button')).toBeNull();
	});
});
