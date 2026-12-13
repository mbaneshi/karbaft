import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { GUIDE } from '$lib/messages/guide';
import { lessonById } from '$lib/lessons';
import LessonLinks from './LessonLinks.svelte';

describe('lesson links', () => {
	it('one lesson reads «این چیست؟»', () => {
		render(LessonLinks, { ids: ['payment'] });
		const a = screen.getByRole('link', { name: GUIDE.whatIsThis });
		expect(a).toHaveAttribute('href', '/admin/guide/payment');
	});
	it('two lessons read their short names', () => {
		render(LessonLinks, { ids: ['website', 'domain'] });
		expect(screen.getByText(GUIDE.helpLabel)).toBeInTheDocument();
		for (const id of ['website', 'domain'] as const) {
			expect(screen.getByRole('link', { name: lessonById(id)!.short })).toHaveAttribute('href', `/admin/guide/${id}`);
		}
		expect(screen.queryByRole('link', { name: GUIDE.whatIsThis })).toBeNull();
	});
	it('no lessons draw nothing', () => {
		const { container } = render(LessonLinks, { ids: [] });
		expect(container.textContent?.trim()).toBe('');
		expect(screen.queryAllByRole('link')).toHaveLength(0);
	});
});
