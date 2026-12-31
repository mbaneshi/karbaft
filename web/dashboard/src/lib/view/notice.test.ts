import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { ViewNode } from '$lib/api/views';
import { Problem } from '$lib/api';
import type { ReadProvider } from './reads';
import ViewTree from './ViewTree.svelte';

const words = 'تا روش ارسال نباشد سفارشی ثبت نمی‌شود.';
const page = (props: Record<string, unknown>, bind?: ViewNode['bind']): ViewNode => ({
	id: '',
	type: 'view',
	children: [{ id: 'n', type: 'view-notice', props: { tone: 'warning', text: words, ...props }, bind }]
});
const reads = (answer: () => Promise<Record<string, unknown>>) => ({ item: answer }) as unknown as ReadProvider;
const bound = { from: 'shop.state' };
const when = { when: '{{item.closed}}' };
const settled = () => new Promise((r) => setTimeout(r, 0));

describe('view-notice', () => {
	it('without a condition is said, with its tone', () => {
		render(ViewTree, { root: page({}), reads: reads(async () => ({})) });
		expect(screen.getByRole('note').textContent).toBe(words);
		expect(screen.getByRole('note').dataset.tone).toBe('warning');
	});

	it('is said when the field is yes', async () => {
		render(ViewTree, { root: page(when, bound), reads: reads(async () => ({ closed: true })) });
		expect(await screen.findByRole('note')).toBeTruthy();
	});

	it.each([
		['no', async () => ({ closed: false })],
		['missing', async () => ({})],
		['a word, not yes', async () => ({ closed: 'yes' })],
		['a failed read', () => Promise.reject(new Error('x'))],
		['a switched-off module', () => Promise.reject(new Problem({ status: 404, code: 'module.disabled', title: '', detail: '' }))],
		['no right', () => Promise.reject(new Problem({ status: 403, code: 'auth.forbidden', title: '', detail: '' }))]
	])('takes no place when the field is %s', async (_, answer) => {
		const { container } = render(ViewTree, { root: page(when, bound), reads: reads(answer) });
		await settled();
		await settled();
		expect(container.textContent?.trim()).toBe('');
		expect(container.querySelector('[aria-busy]')).toBeNull();
	});
});
