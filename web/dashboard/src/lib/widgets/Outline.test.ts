import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import Blocks from './Blocks.svelte';
import { UI } from '$lib/messages/ui';
import { PAGE_JOURNAL, PageJournal, withSectionIds, type Doc } from '$lib/pageOps';
import { PIECE_ACTIONS } from './outline';
import type { BlockDef } from '$lib/types';
import { reactive } from '$lib/testing/reactive.svelte';
import { dom, domDoc, domField } from './outlineDom';
import today from './fixtures/blocks-before-outline.html?raw';

// The page builder's switch is read with getSettings('layout').
const settings = vi.hoisted(() => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/settings', () => settings);
const builder = (on: boolean) => settings.getSettings.mockResolvedValue({ value: { enabled: on }, version: on ? 1 : 0 });
// The site's pieces (stage 5c-2).
const pieces = vi.hoisted(() => ({ listPieces: vi.fn(), savePiece: vi.fn(), adoptPiece: vi.fn(), pieceUses: vi.fn(), listShipped: vi.fn() }));
vi.mock('$lib/api/compositions', () => pieces);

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
const span = {
	'x-label': 'جای در شبکه',
	anyOf: [
		choice('', ['1', '2', 'full'], ['یک ستون', 'دو ستون', 'تمام عرض']),
		{
			type: 'object',
			required: ['base'],
			properties: { base: { type: 'string', enum: ['1', '2', 'full'] }, tablet: choice('', ['1', '2', 'full']), desktop: choice('', ['1', '2', 'full']) }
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
		},
		child: { type: 'object', 'x-order': ['span'], properties: { span } }
	}
};
type B = { id: string; type: string; version?: number; props: Record<string, unknown>; style?: Record<string, unknown>; children?: B[] };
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
	beforeEach(() => {
		settings.getSettings.mockReset();
		pieces.listPieces.mockReset().mockResolvedValue([]);
	});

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

	it("a card in a grid is offered its place in the grid, and only there", async () => {
		builder(false);
		const { value } = mount({ sections: [{ blocks: [box('g1', 'grid', [text('t1')]), box('s1', 'stack', [text('t2')]), text('t3')] }] });
		// One fold: the grid's child. The stack's child, the grid and the top-level card have none.
		const folds = screen.getAllByText(UI.blockSpan);
		expect(folds).toHaveLength(1);
		await fireEvent.click(folds[0]);
		const set = screen.getByRole('group', { name: 'جای در شبکه' });
		await choose(set, UI.everywhere, 'دو ستون');
		expect(value.sections[0].blocks[0].children![0].style).toEqual({ span: '2' });
		await choose(set, UI.fromTablet, 'تمام عرض');
		expect(value.sections[0].blocks[0].children![0].style).toEqual({ span: { base: '2', tablet: 'full' } });
		await choose(set, UI.everywhere, 'پیش‌فرض');
		expect(value.sections[0].blocks[0].children![0].style).toBeUndefined();
	});

	it('a card moved out of a grid loses its span by itself', async () => {
		builder(false);
		const grid = box('g1', 'grid', [{ ...text('t1'), style: { span: '2' } }]);
		const { value } = mount({ sections: [{ blocks: [grid] }] });
		await fireEvent.click(screen.getByRole('button', { name: UI.outOf }));
		await waitFor(() => expect(value.sections[0].blocks.map((b) => b.id)).toEqual(['g1', 't1']));
		await waitFor(() => expect(value.sections[0].blocks[1].style).toBeUndefined());
	});

	it('a grid turned into a stack takes the span off its cards', async () => {
		builder(false);
		const { value } = mount({ sections: [{ blocks: [box('g1', 'grid', [{ ...text('t1'), style: { span: { base: '1', tablet: '2' }, space_after: 's' } }])] }] });
		expect(value.sections[0].blocks[0].children![0].style).toHaveProperty('span');
		value.sections[0].blocks[0].type = 'stack';
		await waitFor(() => expect(value.sections[0].blocks[0].children![0].style).toEqual({ space_after: 's' }));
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
		// fixtures/blocks-before-outline.html: Blocks.svelte as it draws a page with the builder off.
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

// --- pieces (UI primitives stage 5c-2) ---------------------------------------

const image = { type: 'image', label: 'تصویر', group: 'content', schema: { type: 'object', properties: { image_src: { type: 'string', 'x-label': 'تصویر' } } } } as BlockDef;
const pieceField = { ...field, 'x-blocks': [...field['x-blocks'], image] };
const row = (version: number) => ({
	id: `r${version}`,
	version: 1,
	data: {
		type: 'lib_row',
		version,
		label: 'ردیف',
		hint: '',
		description: '',
		region: 'page',
		schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } },
		variants: [{ id: 'card', label: 'کارت', body: { id: 'box', type: 'box', props: {} } }],
		slots: [{ name: 'media', label: 'جای تصویر', accepts: ['image'], max: 1 }],
		fixtures: [{ title: 'نمونه' }]
	}
});
const instance = (version: number, fill: B[] = []): B & { version: number } => ({
	id: 'pr1',
	type: 'lib_row',
	version,
	props: { title: 'یک' },
	children: [{ id: 'pr1-media', type: 'slot', props: { name: 'media' }, children: fill }]
});

function mountPieces(doc: { sections: { id?: string; blocks: B[] }[] }, actions?: { detach: (id: string) => Promise<void>; reload: () => Promise<void> }) {
	const value = reactive(structuredClone(doc) as { sections: { id?: string; blocks: B[] }[] });
	const journal = new PageJournal(withSectionIds(structuredClone(doc) as Doc));
	const context = new Map<unknown, unknown>([[PAGE_JOURNAL, journal]]);
	if (actions) context.set(PIECE_ACTIONS, actions);
	const r = render(Blocks, { props: { id: 'f-doc', label: 'محتوا', field: pieceField as never, value: value as never }, context });
	return { value, journal, ...r };
}

describe('Outline: pieces (UI primitives stage 5c-2)', () => {
	beforeEach(() => {
		settings.getSettings.mockReset();
		for (const f of Object.values(pieces)) f.mockReset();
		pieces.listPieces.mockResolvedValue([row(1), row(2)]);
	});

	it('save a selection as a piece', async () => {
		builder(true);
		pieces.savePiece.mockResolvedValue({ type: 'lib_x', version: 1 });
		const { value } = mountPieces({ sections: [{ blocks: [text('t1'), text('t2')] }] });
		const picks = await screen.findAllByRole('checkbox', { name: UI.select });
		await fireEvent.click(picks[0]);
		await fireEvent.click(screen.getByRole('button', { name: UI.saveAsPiece }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.input(within(dialog).getByRole('textbox', { name: UI.pieceName }), { target: { value: 'متن من' } });
		await fireEvent.click(within(dialog).getByRole('checkbox', { name: new RegExp(UI.perUse) }));
		await fireEvent.click(within(dialog).getByRole('button', { name: UI.savePiece }));
		await waitFor(() => expect(pieces.savePiece).toHaveBeenCalledTimes(1));
		const [piece, base] = pieces.savePiece.mock.calls[0];
		expect(base).toBe(0);
		expect(piece.label).toBe('متن من');
		expect(piece.variants[0].body).toEqual({ id: 't1', type: 'text', props: { markdown: '{{props.markdown}}' } });
		expect(piece.fixtures).toEqual([{ markdown: 't1' }]);
		// The instance takes the type and version the server saved.
		await waitFor(() => expect(value.sections[0].blocks[0].type).toBe('lib_x'));
		expect(value.sections[0].blocks[0]).toMatchObject({ version: 1, props: { markdown: 't1' } });
		expect(value.sections[0].blocks[1].id).toBe('t2');
	});

	it('fill a slot', async () => {
		builder(true);
		const { value } = mountPieces({ sections: [{ blocks: [instance(2)] }] });
		const slot = await screen.findByRole('group', { name: 'جای تصویر' });
		await fireEvent.click(within(slot).getByRole('button', { name: new RegExp(UI.addInSlot) }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: /تصویر/ }));
		const fill = value.sections[0].blocks[0].children![0];
		expect(fill.children!.map((b) => b.type)).toEqual(['image']);
		// At its max (1): no more picker.
		await waitFor(() => expect(within(slot).queryByRole('button', { name: new RegExp(UI.addInSlot) })).toBeNull());
	});

	it('a slot refuses what it does not accept', async () => {
		builder(true);
		mountPieces({ sections: [{ blocks: [instance(2)] }] });
		const slot = await screen.findByRole('group', { name: 'جای تصویر' });
		await fireEvent.click(within(slot).getByRole('button', { name: new RegExp(UI.addInSlot) }));
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).queryByRole('button', { name: /متن/ })).toBeNull();
		expect(within(dialog).queryByRole('button', { name: /پشته/ })).toBeNull();
		expect(within(dialog).getByRole('button', { name: /تصویر/ })).toBeInTheDocument();
	});

	it('update available offers here or everywhere', async () => {
		builder(true);
		const changeset = {
			id: 'c9',
			status: 'proposed',
			summary: 'به‌روزرسانی «ردیف» به نسخهٔ 2 در 3 صفحه',
			changes: [],
			stale: false
		};
		pieces.adoptPiece.mockResolvedValue(changeset);
		const { value, journal } = mountPieces({ sections: [{ blocks: [instance(1)] }] });
		const card = await screen.findByRole('group', { name: 'ردیف' });
		expect(await within(card).findByText(new RegExp(UI.newerVersion))).toBeInTheDocument();
		await fireEvent.click(within(card).getByRole('button', { name: UI.adoptAll }));
		await waitFor(() => expect(pieces.adoptPiece).toHaveBeenCalledWith('lib_row', 2));
		expect(await screen.findByText(changeset.summary)).toBeInTheDocument();
		expect(value.sections[0].blocks[0].version).toBe(1);
		await fireEvent.click(within(card).getByRole('button', { name: UI.pinHere }));
		expect(value.sections[0].blocks[0].version).toBe(2);
		expect(journal.ops).toEqual([{ op: 'pin', id: 'pr1', version: 2 }]);
		await waitFor(() => expect(within(card).queryByText(new RegExp(UI.newerVersion))).toBeNull());
	});

	it('detach asks first', async () => {
		builder(true);
		const detach = vi.fn().mockResolvedValue(undefined);
		mountPieces({ sections: [{ blocks: [instance(2)] }] }, { detach, reload: vi.fn() });
		const card = await screen.findByRole('group', { name: 'ردیف' });
		await fireEvent.click(within(card).getByRole('button', { name: UI.detach }));
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).getByText(UI.detachConfirm)).toBeInTheDocument();
		expect(detach).not.toHaveBeenCalled();
		await fireEvent.click(within(dialog).getByRole('button', { name: UI.detachYes }));
		await waitFor(() => expect(detach).toHaveBeenCalledWith('pr1'));
	});
});

// --- twins (UI primitives stage 5d) ------------------------------------------

const hero = {
	type: 'hero',
	label: 'بنر بالای صفحه',
	group: 'content',
	schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } },
	variants: [
		{ id: 'centered', label: 'وسط‌چین', description: '' },
		{ id: 'plain', label: 'ساده', description: '' }
	]
} as BlockDef;
const twinField = { ...field, 'x-blocks': [...field['x-blocks'], hero] };

function mountTwins(doc: { sections: { id?: string; blocks: B[] }[] }) {
	const value = reactive(structuredClone(doc) as { sections: { id?: string; blocks: B[] }[] });
	const journal = new PageJournal(withSectionIds(structuredClone(doc) as Doc));
	const context = new Map<unknown, unknown>([[PAGE_JOURNAL, journal]]);
	const r = render(Blocks, { props: { id: 'f-doc', label: 'محتوا', field: twinField as never, value: value as never }, context });
	return { value, journal, ...r };
}

describe('Outline: twins (UI primitives stage 5d)', () => {
	beforeEach(() => {
		settings.getSettings.mockReset();
		for (const f of Object.values(pieces)) f.mockReset();
		pieces.listPieces.mockResolvedValue([]);
		pieces.listShipped.mockResolvedValue([{ type: 'hero', version: 2, label: 'بنر بالای صفحه', variants: ['centered', 'plain'] }]);
	});

	it('convert a block to its twin and back', async () => {
		builder(true);
		const { value, journal } = mountTwins({ sections: [{ blocks: [{ id: 'h1', type: 'hero', props: { title: 'سلام' } }] }] });
		const card = await screen.findByRole('group', { name: 'بنر بالای صفحه' });
		await fireEvent.click(await within(card).findByRole('button', { name: UI.toTwin }));
		expect(value.sections[0].blocks[0].version).toBe(2);
		expect(journal.ops).toEqual([{ op: 'pin', id: 'h1', version: 2 }]);
		expect(await within(card).findByRole('heading', { name: new RegExp(UI.versionWord) })).toBeInTheDocument();
		await fireEvent.click(await within(card).findByRole('button', { name: UI.toTemplate }));
		expect('version' in value.sections[0].blocks[0]).toBe(false);
		expect(journal.ops).toEqual([
			{ op: 'pin', id: 'h1', version: 2 },
			{ op: 'pin', id: 'h1', version: 1 }
		]);
		await within(card).findByRole('button', { name: UI.toTwin });
	});

	it('with the builder off no convert is offered', async () => {
		builder(false);
		mountTwins({ sections: [{ blocks: [{ id: 'h1', type: 'hero', props: { title: 'سلام' } }] }] });
		const card = await screen.findByRole('group', { name: 'بنر بالای صفحه' });
		await waitFor(() => expect(settings.getSettings).toHaveBeenCalled());
		expect(within(card).queryByRole('button', { name: UI.toTwin })).toBeNull();
		expect(pieces.listShipped).not.toHaveBeenCalled();
	});

	it('with the builder on the picker places the twin', async () => {
		builder(true);
		const { value } = mountTwins({ sections: [{ blocks: [] }] });
		await waitFor(() => expect(pieces.listShipped).toHaveBeenCalled());
		await fireEvent.click(await screen.findByRole('button', { name: new RegExp(UI.addBlockHere) }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: /بنر بالای صفحه/ }));
		expect(value.sections[0].blocks[0]).toMatchObject({ type: 'hero', version: 2, props: {} });
	});
});
