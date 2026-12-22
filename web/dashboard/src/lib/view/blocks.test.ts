import { render, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));

import type { ViewNode } from '$lib/api/views';
import { galleryReads } from './galleryReads';
import ViewTree from './ViewTree.svelte';

/**
 * The views the operator home is made of (#804, step 1), each drawn through
 * `ViewTree` from a node with literal props, as a screen document draws it.
 */
const root = (...children: ViewNode[]): ViewNode => ({ id: '', type: 'view', children });

const draw = (node: ViewNode) => render(ViewTree, { props: { root: root(node), reads: galleryReads } }).container;

afterEach(() => {
	document.body.innerHTML = '';
});

describe('view-section', () => {
	const card: ViewNode = { id: 'c', type: 'stat-card', props: { label: 'قابل استفاده', value: 7, compare: false } };

	it('a section is a region named by its heading, with its link', () => {
		const node: ViewNode = { id: 's', type: 'view-section', props: { title: 'پول و مصرف', href: '/usage', more: 'گزارش مصرف' }, children: [card] };
		const region = within(draw(node)).getByRole('region', { name: 'پول و مصرف' });
		expect(region.tagName).toBe('SECTION');
		const heading = within(region).getByRole('heading', { level: 2, name: 'پول و مصرف' });
		expect(region.getAttribute('aria-labelledby')).toBe(heading.id);
		const link = within(region).getByRole('link', { name: 'گزارش مصرف' });
		expect(link).toHaveAttribute('href', '/admin/usage');
		expect(within(region).getByRole('article', { name: 'قابل استفاده' })).toHaveTextContent('۷');
		// the heading and its link come before what the section holds
		const order = heading.compareDocumentPosition(within(region).getByRole('article'));
		expect(order & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('without href there is no link', () => {
		const node: ViewNode = { id: 's', type: 'view-section', props: { title: 'سرورها و سایت‌ها', more: 'سایت‌های مشتری' }, children: [card] };
		const region = within(draw(node)).getByRole('region', { name: 'سرورها و سایت‌ها' });
		expect(within(region).queryByRole('link')).toBeNull();
		expect(within(region).getByRole('article', { name: 'قابل استفاده' })).toBeInTheDocument();
	});

	it('a link without its own words is named by what it leads to', () => {
		const node: ViewNode = { id: 's', type: 'view-section', props: { title: 'پول و مصرف', href: '/usage' } };
		const region = within(draw(node)).getByRole('region', { name: 'پول و مصرف' });
		expect(within(region).getByRole('link', { name: 'پول و مصرف' })).toHaveAttribute('href', '/admin/usage');
	});
});
