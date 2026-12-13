import { render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const params = vi.hoisted(() => ({ id: 'website' }));
vi.mock('$app/state', () => ({ page: { params } }));

import { LESSONS } from '$lib/lessons';
import { GUIDE } from '$lib/messages/guide';
import Index from './+page.svelte';
import One from './[id]/+page.svelte';

beforeEach(() => {
	params.id = 'website';
});

describe('guide', () => {
	it('the guide lists every lesson with a link to it', () => {
		render(Index);
		for (const l of LESSONS) {
			const a = screen.getByRole('link', { name: l.title });
			expect(a.getAttribute('href')).toMatch(new RegExp(`/guide/${l.id}$`));
		}
		expect(screen.getByText(GUIDE.description)).toBeInTheDocument();
	});

	it('a known lesson shows its title', () => {
		render(One);
		expect(screen.getByRole('heading', { level: 1, name: LESSONS[0].title })).toBeInTheDocument();
	});

	it('an unknown lesson says so and links back', () => {
		params.id = 'xyz';
		render(One);
		expect(screen.getByText('این درس پیدا نشد')).toBeInTheDocument();
		expect(screen.getByRole('link', { name: GUIDE.back }).getAttribute('href')).toMatch(/\/guide$/);
	});
});
