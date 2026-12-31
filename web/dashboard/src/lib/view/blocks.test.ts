import { render, within } from '@testing-library/svelte';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));

import type { ViewDefinition, ViewNode } from '$lib/api/views';
import { formatValue } from '$lib/components/data/format';
import { HOME } from '$lib/messages/home';
import { KIT_DATA } from '$lib/messages/kit-data';
import served from '../../../e2e/fixtures/views.json';
import { galleryReads } from './galleryReads';
import type { Figure, StatusRow } from './operatorItems';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

/**
 * The views the operator home is made of (#804, step 1), each drawn through
 * `ViewTree` from a node with literal props, as a screen document draws it.
 */
const root = (...children: ViewNode[]): ViewNode => ({ id: '', type: 'view', children });

const draw = (node: ViewNode) => render(ViewTree, { props: { root: root(node), reads: galleryReads } }).container;

const DEFS = served.views as unknown as ViewDefinition[];

/** A fixture's node, as its view Definition holds it. */
function fixture(type: string, id: string): ViewNode {
	const node = DEFS.find((d) => d.type === type)?.fixtures.find((f) => f.id === id)?.node;
	if (!node) throw new Error(`no fixture ${type} ${id}`);
	return node;
}

afterEach(() => {
	document.body.innerHTML = '';
});

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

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

describe('the status lists', () => {
	const EMPTY = { emptyTitle: 'چیزی منتظر تصمیم شما نیست.', emptyText: 'هر وقت کاری به تأیید شما نیاز داشته باشد، اینجا می‌آید.' };
	const list = (entries: StatusRow[], props: Record<string, unknown> = {}, type = 'inbox-list'): ViewNode => ({ id: 'l', type, props: { entries, ...EMPTY, ...props } });
	const rows = (n: number): StatusRow[] => Array.from({ length: n }, (_, i) => ({ key: `k${i}`, title: `مورد ${i}` }));

	it('a status list is a list of rows with a state and a time', () => {
		const node = fixture('inbox-list', 'waiting');
		const entries = node.props!.entries as StatusRow[];
		expect(entries).toHaveLength(3);
		const ul = within(draw(node)).getByRole('list');
		const items = within(ul).getAllByRole('listitem');
		expect(items).toHaveLength(3);
		entries.forEach((e, i) => {
			expect(items[i]).toHaveTextContent(e.title);
			expect(items[i]).toHaveTextContent(e.sub!);
			expect(items[i]).toHaveTextContent(e.when!);
		});
		// only the row marked from outside content carries a state
		const marked = entries.findIndex((e) => e.state);
		expect(marked).toBe(2);
		expect(within(items[marked]).getByText(entries[marked].state!)).toHaveClass('badge', 'warning');
		expect(ul.querySelectorAll('.badge')).toHaveLength(1);
	});

	it('the three list types draw the same list', () => {
		for (const type of ['inbox-list', 'host-list', 'request-list']) {
			const c = draw(list(rows(2), {}, type));
			expect(within(c).getAllByRole('listitem'), type).toHaveLength(2);
			document.body.innerHTML = '';
		}
	});

	it('a name marked left to right is drawn left to right', () => {
		const entries: StatusRow[] = [
			{ key: 'a', title: 'clinic.example.ir', ltr: true, sub: 'mizban-1', subLtr: true },
			{ key: 'b', title: 'کلینیک لبخند', sub: 'شیراز' }
		];
		const c = draw(list(entries, {}, 'host-list'));
		expect(within(c).getByText('clinic.example.ir')).toHaveAttribute('dir', 'ltr');
		expect(within(c).getByText('mizban-1')).toHaveAttribute('dir', 'ltr');
		expect(within(c).getByText('کلینیک لبخند')).not.toHaveAttribute('dir');
		expect(within(c).getByText('شیراز')).not.toHaveAttribute('dir');
	});

	it('only the first rows show, and the rest is a count', () => {
		const c = draw(list(rows(7), { limit: 5, count: 9 }));
		expect(within(c).getAllByRole('listitem')).toHaveLength(5);
		expect(within(c).getByText(HOME.more(4))).toBeInTheDocument();
		expect(HOME.more(4)).toContain('۴');
		expect(c).not.toHaveTextContent('مورد 5');
	});

	it('without a limit five rows show, and a list that fits says nothing more', () => {
		const long = draw(list(rows(7)));
		expect(within(long).getAllByRole('listitem')).toHaveLength(5);
		expect(within(long).getByText(HOME.more(2))).toBeInTheDocument();
		document.body.innerHTML = '';
		const short = draw(list(rows(3), { count: 3 }));
		expect(within(short).getAllByRole('listitem')).toHaveLength(3);
		expect(short).not.toHaveTextContent(HOME.more(0));
		expect(short.querySelector('.more')).toBeNull();
	});

	it('the empty state shows only when nothing is missing', () => {
		const empty = draw(list([]));
		expect(within(empty).getByText(EMPTY.emptyTitle)).toBeInTheDocument();
		expect(within(empty).getByText(EMPTY.emptyText)).toBeInTheDocument();
		expect(within(empty).queryByRole('list')).toBeNull();
		document.body.innerHTML = '';
		const partial = draw(list([], { note: 'بخشی از فهرست در دسترس نیست.' }));
		expect(within(partial).getByText('بخشی از فهرست در دسترس نیست.')).toBeInTheDocument();
		expect(within(partial).queryByText(EMPTY.emptyTitle)).toBeNull();
		document.body.innerHTML = '';
		// a note beside rows: both show
		const both = draw(list(rows(1), { note: 'بخشی از فهرست در دسترس نیست.' }));
		expect(within(both).getAllByRole('listitem')).toHaveLength(1);
		expect(within(both).getByText('بخشی از فهرست در دسترس نیست.')).toBeInTheDocument();
	});

	it("a row's text is drawn as text", () => {
		const hostile = '<img src=x>';
		const c = draw(list([{ key: 'a', title: hostile, sub: hostile, state: hostile, when: hostile }]));
		const li = within(c).getByRole('listitem');
		expect(within(li).getAllByText(hostile)).toHaveLength(4);
		expect(c.querySelector('img')).toBeNull();
	});
});

describe('wallet-figures', () => {
	const latinDigit = (text: string) => [...text].some((ch) => ch >= '0' && ch <= '9');

	it('the figures are stat cards in rial with no comparison', () => {
		const node = fixture('wallet-figures', 'prepaid');
		const figures = node.props!.figures as Figure[];
		expect(figures).toHaveLength(3);
		const c = draw(node);
		const cards = within(c).getAllByRole('article');
		expect(cards).toHaveLength(3);
		figures.forEach((f, i) => {
			expect(f.format).toBe('rial');
			expect(cards[i]).toHaveAttribute('aria-label', f.label);
			expect(cards[i]).toHaveTextContent(formatValue(f.value, 'rial'));
			expect(cards[i]).toHaveTextContent('ریال');
			expect(latinDigit(cards[i].textContent ?? ''), f.label).toBe(false);
		});
		// a balance has no previous period: no card says anything of one
		expect(c).not.toHaveTextContent(KIT_DATA.noPrevious);
		expect(c.querySelector('.trend')).toBeNull();
		expect(cards[2]).toHaveTextContent(figures[2].hint!);
		expect(within(c).queryByRole('status')).toBeNull();
	});

	it('in free mode the note shows under the figures', () => {
		const node = fixture('wallet-figures', 'free');
		const c = draw(node);
		const cards = within(c).getAllByRole('article');
		expect(cards).toHaveLength(3);
		const note = within(c).getByRole('status');
		expect(note).toHaveTextContent(node.props!.note as string);
		expect(cards[2].compareDocumentPosition(note) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});
});
