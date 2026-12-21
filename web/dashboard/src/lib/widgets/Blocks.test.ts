import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Blocks from './Blocks.svelte';
import { UI } from '$lib/messages/ui';
import type { BlockDef } from '$lib/types';
import { reactive } from '$lib/testing/reactive.svelte';

const xBlocks: BlockDef[] = [
	{
		type: 'hero',
		label: 'بنر',
		hint: 'عنوان بزرگ در آغاز صفحه.',
		schema: {
			type: 'object',
			required: ['title'],
			properties: { title: { type: 'string', 'x-label': 'عنوان' } }
		},
		variants: [
			{ id: 'centered', label: 'وسط‌چین', hint: 'وسط، روی کادر.', description: '' },
			{ id: 'split', label: 'با تصویر', hint: 'متن یک طرف، تصویر طرف دیگر.', description: '' }
		]
	},
	{
		type: 'text',
		label: 'متن',
		schema: { type: 'object', properties: { markdown: { type: 'string', 'x-label': 'متن' } } }
	}
];
const chrome: BlockDef = { type: 'header', label: 'سربرگ سایت', group: 'chrome', schema: { type: 'object', properties: {} } };
const field = {
	'x-widget': 'blocks',
	'x-blocks': [{ ...xBlocks[0], group: 'intro' }, { ...xBlocks[1], group: 'content' }, chrome],
	'x-block-groups': [
		{ id: 'intro', label: 'معرفی' },
		{ id: 'content', label: 'محتوا' },
		{ id: 'chrome', label: 'سربرگ و پانویس' }
	]
};
const block = (id: string, type: string, props = {}) => ({ id, type, props });

describe('Blocks', () => {
	it('adds a hero block from the picker, which shows its title field', async () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [{ blocks: [] }] }) });
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(UI.addBlockHere) }));
		await fireEvent.click(await screen.findByRole('button', { name: /بنر/ }));
		expect(screen.getByLabelText('عنوان')).toBeInTheDocument();
	});

	it('the picker offers page blocks only, grouped, with their hints', async () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [{ blocks: [] }] }) });
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(UI.addBlockHere) }));
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).getAllByRole('heading', { level: 3 }).map((h) => h.textContent)).toEqual(['معرفی', 'محتوا']);
		expect(within(dialog).queryByText('سربرگ سایت')).toBeNull();
		expect(within(dialog).getByText('عنوان بزرگ در آغاز صفحه.')).toBeInTheDocument();
	});

	it('numbers sections in Persian digits', () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [{ blocks: [] }, { blocks: [] }, { blocks: [] }] }) });
		expect(screen.getByRole('heading', { name: 'بخش ۳' })).toBeInTheDocument();
		expect(screen.queryByText(/بخش 3/)).toBeNull();
	});

	it('adds a section', async () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [] }) });
		await fireEvent.click(screen.getByRole('button', { name: UI.addSection }));
		expect(screen.getByRole('button', { name: new RegExp(UI.addBlockHere) })).toBeInTheDocument();
	});

	it('a new section gets an id', async () => {
		const value = reactive<{ sections: { id?: string; blocks: ReturnType<typeof block>[] }[] }>({ sections: [{ blocks: [] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		await fireEvent.click(screen.getByRole('button', { name: UI.addSection }));
		expect(value.sections.at(-1)!.id).toMatch(/^s-[a-z0-9]{8}$/);
		expect(value.sections[0].id).toBeUndefined();
	});

	it('moves a block down, swapping the order', async () => {
		const value = reactive({
			sections: [{ blocks: [block('b-aaaaaaaa', 'hero', { title: 'اول' }), block('b-bbbbbbbb', 'hero', { title: 'دوم' })] }]
		});
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const before = screen.getAllByLabelText('عنوان') as HTMLInputElement[];
		expect(before.map((i) => i.value)).toEqual(['اول', 'دوم']);
		await fireEvent.click(screen.getAllByRole('button', { name: UI.moveDown })[0]);
		const after = screen.getAllByLabelText('عنوان') as HTMLInputElement[];
		expect(after.map((i) => i.value)).toEqual(['دوم', 'اول']);
	});

	it('removes a block', async () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'hero', { title: 'اول' })] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		await fireEvent.click(screen.getByRole('button', { name: UI.removeBlock }));
		expect(screen.queryByLabelText('عنوان')).toBeNull();
	});

	it('shows an error under the right block field', () => {
		const value = reactive({
			sections: [{ blocks: [block('b-aaaaaaaa', 'hero', {}), block('b-bbbbbbbb', 'hero', {})] }]
		});
		render(Blocks, {
			id: 'f-doc',
			label: 'محتوا',
			field,
			value,
			errorCodes: { '/sections/0/blocks/1/props/title': 'minLength' }
		});
		const groups = screen.getAllByRole('group', { name: 'بنر' });
		expect(within(groups[0]).queryByRole('alert')).toBeNull();
		expect(within(groups[1]).getByRole('alert')).toHaveTextContent('کوتاه‌تر از حد مجاز است.');
	});

	it('shows unknown-type and duplicate-id errors on the block', () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'nope')] }] });
		render(Blocks, {
			id: 'f-doc',
			label: 'محتوا',
			field,
			value,
			errorCodes: {
				'/sections/0/blocks/0/type': 'block.unknown',
				'/sections/0/blocks/0/id': 'block.duplicate_id'
			}
		});
		expect(screen.getAllByRole('alert')).toHaveLength(2);
	});

	it('keeps ZWNJ in typed text', async () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'hero', {})] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const input = screen.getByLabelText('عنوان') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: 'می‌خواهم' } });
		expect(input.value).toBe('می‌خواهم');
		expect(value.sections[0].blocks[0].props).toEqual({ title: 'می‌خواهم' });
	});

	it('picks a layout; the default layout is stored as no variant', async () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'hero', { title: 'x' })] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const layouts = screen.getByRole('group', { name: UI.blockVariant });
		expect(within(layouts).getByRole('radio', { name: /وسط‌چین/ })).toBeChecked();
		expect(within(layouts).getByText('متن یک طرف، تصویر طرف دیگر.')).toBeInTheDocument();
		await fireEvent.click(within(layouts).getByRole('radio', { name: /با تصویر/ }));
		expect((value.sections[0].blocks[0] as { variant?: string }).variant).toBe('split');
		await fireEvent.click(within(layouts).getByRole('radio', { name: /وسط‌چین/ }));
		expect('variant' in value.sections[0].blocks[0]).toBe(false);
	});

	it('sets and clears a section band', async () => {
		const value = reactive({ sections: [{ blocks: [] }] as { band?: 'muted'; blocks: never[] }[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const band = screen.getByRole('group', { name: UI.sectionBand });
		expect(within(band).getByRole('radio', { name: UI.bandNone })).toBeChecked();
		await fireEvent.click(within(band).getByRole('radio', { name: UI.bandMuted }));
		expect(value.sections[0].band).toBe('muted');
		await fireEvent.click(within(band).getByRole('radio', { name: UI.bandNone }));
		expect('band' in value.sections[0]).toBe(false);
	});

	it('has no layout picker for a one-layout block', () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		expect(screen.queryByRole('group', { name: UI.blockVariant })).toBeNull();
	});
});

describe('reordering blocks', () => {
	const three = () => reactive({ sections: [{ blocks: ['a', 'b', 'c'].map((id) => ({ id, type: 'text', props: {} })) }] });
	const ids = (v: ReturnType<typeof three>) => v.sections[0].blocks.map((b: { id: string }) => b.id);

	it('announces where a block went when moved with the keyboard buttons', async () => {
		const value = three();
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		await fireEvent.click(screen.getAllByRole('button', { name: 'بردن به پایین' })[0]);
		expect(ids(value)).toEqual(['b', 'a', 'c']);
		expect(screen.getByRole('status')).toHaveTextContent('به جای ۲ رفت');
	});

	it('drags a block by its handle to the place under the pointer', async () => {
		const value = three();
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const blocks = [...document.querySelectorAll<HTMLElement>('.block')];
		blocks.forEach((el, n) => (el.getBoundingClientRect = () => ({ top: n * 100, height: 90, bottom: n * 100 + 90, left: 0, right: 0, width: 0, x: 0, y: n * 100, toJSON() {} }) as DOMRect));
		const handle = screen.getAllByRole('button', { name: 'کشیدن' })[0];
		await fireEvent.pointerDown(handle, { clientY: 40, pointerId: 1 });
		await fireEvent.pointerMove(window, { clientY: 260, pointerId: 1 });
		await fireEvent.pointerUp(window, { clientY: 260, pointerId: 1 });
		expect(ids(value)).toEqual(['b', 'c', 'a']);
		expect(screen.getByRole('status')).toHaveTextContent('به جای ۳ رفت');
	});

	it('does not start a drag from a text field', async () => {
		const value = three();
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const field0 = document.querySelector('.block input, .block textarea') as HTMLElement | null;
		if (field0) await fireEvent.pointerDown(field0, { clientY: 10, pointerId: 1 });
		await fireEvent.pointerMove(window, { clientY: 260, pointerId: 1 });
		await fireEvent.pointerUp(window, { clientY: 260, pointerId: 1 });
		expect(ids(value)).toEqual(['a', 'b', 'c']);
	});
});
