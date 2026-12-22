import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import Blocks from './Blocks.svelte';
import { UI } from '$lib/messages/ui';
import { PAGE_JOURNAL, PageJournal, withSectionIds, type Doc } from '$lib/pageOps';
import type { BlockDef } from '$lib/types';
import { reactive } from '$lib/testing/reactive.svelte';
import { dom, domDoc, domField } from './outlineDom';
import today from './fixtures/blocks-before-outline.html?raw';

// The page builder's switch is read with getSettings('layout').
const settings = vi.hoisted(() => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/settings', () => settings);
const builder = (on: boolean) => settings.getSettings.mockResolvedValue({ value: { enabled: on }, version: on ? 1 : 0 });

const choice = (label: string, values: string[], labels = values) => ({
	type: ['string', 'null'],
	enum: [...values, null],
	'x-label': label,
	'x-labels': [...labels, 'پیش‌فرض']
});
const columns = {
	'x-label': 'شمار ستون‌ها',
	anyOf: [
		choice('', ['1', '2', '3'], ['یک ستون', 'دو ستون', 'سه ستون']),
		{
			type: 'object',
			required: ['base'],
			properties: { base: { type: 'string', enum: ['1', '2', '3'] }, tablet: choice('', ['1', '2', '3']), desktop: choice('', ['1', '2', '3']) }
		}
	]
};
const container = (type: string, label: string): BlockDef => ({
	type,
	label,
	group: 'layout',
	accepts: 'page',
	schema: { type: 'object', properties: {} }
});
const field = {
	'x-widget': 'blocks',
	'x-blocks': [
		{ type: 'text', label: 'متن', group: 'content', schema: { type: 'object', properties: { markdown: { type: 'string', 'x-label': 'متن' } } } },
		container('stack', 'پشته'),
		container('grid', 'شبکه'),
		container('box', 'کادر'),
		{ type: 'heading', label: 'تیتر', group: 'layout', schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'متن تیتر' } } } }
	] as BlockDef[],
	'x-block-groups': [
		{ id: 'content', label: 'محتوا' },
		{ id: 'layout', label: 'چیدمان' }
	],
	'x-style': {
		section: { type: 'object', properties: {} },
		block: { type: 'object', 'x-order': ['space_after'], properties: { space_after: choice('فاصلهٔ پس از بلوک', ['s', 'm']) } },
		grid: {
			type: 'object',
			'x-order': ['space_after', 'columns'],
			properties: { space_after: choice('فاصلهٔ پس از بلوک', ['s', 'm']), columns }
		}
	}
};
type B = { id: string; type: string; props: Record<string, unknown>; style?: Record<string, unknown>; children?: B[] };
const text = (id: string): B => ({ id, type: 'text', props: { markdown: id } });
const box = (id: string, type: string, children: B[]): B => ({ id, type, props: {}, children });

function mount(doc: Doc | { sections: { id?: string; blocks: B[] }[] }) {
	const value = reactive(structuredClone(doc) as { sections: { id?: string; blocks: B[] }[] });
	const journal = new PageJournal(withSectionIds(structuredClone(doc) as Doc));
	const r = render(Blocks, {
		props: { id: 'f-doc', label: 'محتوا', field: field as never, value: value as never },
		context: new Map([[PAGE_JOURNAL, journal]])
	});
	return { value, journal, ...r };
}

/** Opens the select labelled `label` (inside `within`) and picks the option `name`. */
async function choose(where: HTMLElement, label: string, name: string) {
	// A list left open by the last choice is closed first.
	for (const open of screen.queryAllByRole('listbox')) await fireEvent.keyDown(open, { key: 'Escape' });
	await waitFor(() => expect(screen.queryAllByRole('option')).toHaveLength(0));
	const trigger = within(where).getByRole('combobox', { name: new RegExp(label) });
	await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
	await fireEvent.pointerUp(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
	const option = await screen.findByRole('option', { name });
	await fireEvent.pointerDown(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
	await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
	await fireEvent.click(option);
}

describe('Outline (UI primitives stage 5b-2)', () => {
	beforeEach(() => settings.getSettings.mockReset());

	it('shows nested nodes', async () => {
		builder(false);
		mount({ sections: [{ blocks: [box('b1', 'box', [box('g1', 'grid', [text('t1'), text('t2')])])] }] });
		const outer = screen.getByRole('group', { name: 'کادر' });
		const grid = within(outer).getByRole('group', { name: 'شبکه' });
		expect(within(grid).getAllByRole('group', { name: 'متن' })).toHaveLength(2);
	});

	it('wrap selected blocks in a stack', async () => {
		builder(true);
		const { value, journal } = mount({ sections: [{ blocks: [text('t1'), text('t2'), text('t3')] }] });
		const picks = await screen.findAllByRole('checkbox', { name: UI.select });
		await fireEvent.click(picks[0]);
		await fireEvent.click(picks[1]);
		const bar = screen.getByRole('group', { name: UI.wrapIn });
		await fireEvent.click(within(bar).getByRole('button', { name: 'پشته' }));
		const blocks = value.sections[0].blocks;
		expect(blocks.map((b) => b.type)).toEqual(['stack', 'text']);
		expect(blocks[0].children!.map((b) => b.id)).toEqual(['t1', 't2']);
		expect(journal.ops).toEqual([{ op: 'wrap', ids: ['t1', 't2'], node: { id: blocks[0].id, type: 'stack', props: {} } }]);
	});

	it('only side-by-side blocks can be wrapped', async () => {
		builder(true);
		mount({ sections: [{ blocks: [text('t1'), text('t2'), text('t3')] }] });
		const picks = await screen.findAllByRole('checkbox', { name: UI.select });
		await fireEvent.click(picks[0]);
		await fireEvent.click(picks[2]);
		expect(screen.queryByRole('group', { name: UI.wrapIn })).toBeNull();
	});

	it('unwrap a stack', async () => {
		builder(false);
		const { value, journal } = mount({ sections: [{ blocks: [box('s1', 'stack', [text('t1'), text('t2')]), text('t3')] }] });
		await fireEvent.click(screen.getByRole('button', { name: UI.unwrap }));
		expect(value.sections[0].blocks.map((b) => b.id)).toEqual(['t1', 't2', 't3']);
		expect(journal.ops).toEqual([{ op: 'unwrap', id: 's1' }]);
	});

	it('move into and out of a container', async () => {
		builder(false);
		const { value } = mount({ sections: [{ blocks: [box('s1', 'stack', [text('t1')]), text('t2')] }] });
		await fireEvent.click(screen.getByRole('button', { name: UI.intoAbove }));
		expect(value.sections[0].blocks.map((b) => b.id)).toEqual(['s1']);
		expect(value.sections[0].blocks[0].children!.map((b) => b.id)).toEqual(['t1', 't2']);
		const outs = screen.getAllByRole('button', { name: UI.outOf });
		expect(outs).toHaveLength(2);
		await fireEvent.click(outs[1]);
		expect(value.sections[0].blocks.map((b) => b.id)).toEqual(['s1', 't2']);
		expect(value.sections[0].blocks[0].children!.map((b) => b.id)).toEqual(['t1']);
	});

	it('a style form per node writes steps only', async () => {
		builder(true);
		const { value } = mount({ sections: [{ blocks: [box('g1', 'grid', [text('t1')])] }] });
		await fireEvent.click(screen.getByText(UI.containerStyle));
		const set = screen.getByRole('group', { name: 'شمار ستون‌ها' });
		await choose(set, UI.everywhere, 'سه ستون');
		expect(value.sections[0].blocks[0].style).toEqual({ columns: '3' });
		await choose(set, UI.fromTablet, 'دو ستون');
		expect(value.sections[0].blocks[0].style).toEqual({ columns: { base: '3', tablet: '2' } });
		await choose(set, UI.fromTablet, 'پیش‌فرض');
		expect(value.sections[0].blocks[0].style).toEqual({ columns: '3' });
		await choose(set, UI.everywhere, 'پیش‌فرض');
		expect('style' in value.sections[0].blocks[0]).toBe(false);
	});

	it("with the builder off a page without containers shows today's editor", async () => {
		builder(false);
		const value = reactive(domDoc());
		const { container } = render(Blocks, {
			id: 'f-doc',
			label: 'محتوا',
			field: domField as never,
			value: value as never,
			errorCodes: { '/sections/0/blocks/1/props/markdown': 'minLength', '/sections/0/blocks/0/type': 'block.unknown' }
		});
		await waitFor(() => expect(settings.getSettings).toHaveBeenCalledWith('layout'));
		// fixtures/blocks-before-outline.html: Blocks.svelte as it was before the outline, same doc.
		expect(dom(container) + '\n').toBe(today);
	});

	it('a stored container stays editable with the builder off', async () => {
		builder(false);
		const { value } = mount({ sections: [{ blocks: [box('s1', 'stack', [text('t1')])] }] });
		const stack = screen.getByRole('group', { name: 'پشته' });
		expect(within(stack).getByRole('group', { name: 'متن' })).toBeInTheDocument();
		expect(within(stack).getByText(UI.containerStyle)).toBeInTheDocument();
		expect(screen.queryByRole('checkbox', { name: UI.select })).toBeNull();
		expect(screen.queryByRole('group', { name: UI.wrapIn })).toBeNull();
		// Leaves only from the pickers: a container is a new structure.
		await fireEvent.click(within(stack).getByRole('button', { name: new RegExp(UI.addInContainer) }));
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).queryByRole('button', { name: /شبکه/ })).toBeNull();
		await fireEvent.click(within(dialog).getByRole('button', { name: /تیتر/ }));
		expect(value.sections[0].blocks[0].children!.map((b) => b.type)).toEqual(['text', 'heading']);
		expect(screen.getByRole('button', { name: UI.unwrap })).toBeInTheDocument();
	});
});
