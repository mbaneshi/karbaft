import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { ENTITIES } from '$lib/messages/entities';
import Page from './[type]/+page.svelte';

vi.mock('$app/state', () => ({ page: { params: { type: 'lead' }, url: new URL('http://x/admin/e/lead?status=new') } }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({
	modules: async () => [
		{
			enabled: true,
			entities: [
				{
					type: 'lead',
					label: 'سرنخ',
					label_plural: 'سرنخ‌ها',
					title_field: 'name',
					schema: { type: 'object', properties: { name: { type: 'string' }, status: { type: 'string', enum: ['new', 'won'], 'x-labels': ['جدید', 'موفق'] } } }
				}
			]
		}
	]
}));
vi.mock('$lib/api/entities', () => ({
	listEntities: async () => ({
		items: [
			{ id: '1', version: 1, data: { name: 'تازه', status: 'new' } },
			{ id: '2', version: 1, data: { name: 'بسته', status: 'won' } }
		],
		next: null
	})
}));

describe('a list opened with ?status=', () => {
	it('shows only the rows of that status and offers all of them', async () => {
		render(Page);
		expect(await screen.findByText('تازه')).toBeInTheDocument();
		expect(screen.queryByText('بسته')).toBeNull();
		expect(screen.getByText(ENTITIES.showAll)).toBeInTheDocument();
	});
});
