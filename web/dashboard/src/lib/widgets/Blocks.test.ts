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
		schema: {
			type: 'object',
			required: ['title'],
			properties: { title: { type: 'string', 'x-label': 'عنوان' } }
		},
		variants: [
			{ id: 'centered', label: 'وسط‌چین', description: '' },
			{ id: 'split', label: 'با تصویر', description: '' }
		]
	},
	{
		type: 'text',
		label: 'متن',
		schema: { type: 'object', properties: { markdown: { type: 'string', 'x-label': 'متن' } } }
	}
];
const field = { 'x-widget': 'blocks', 'x-blocks': xBlocks };
const block = (id: string, type: string, props = {}) => ({ id, type, props });

describe('Blocks', () => {
	it('adds a hero block, which shows its title field', async () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [{ blocks: [] }] }) });
		await fireEvent.change(screen.getByLabelText(UI.blockType), { target: { value: 'hero' } });
		await fireEvent.click(screen.getByRole('button', { name: UI.addBlock }));
		expect(screen.getByLabelText('عنوان')).toBeInTheDocument();
	});

	it('adds a section', async () => {
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: reactive({ sections: [] }) });
		await fireEvent.click(screen.getByRole('button', { name: UI.addSection }));
		expect(screen.getByRole('button', { name: UI.addBlock })).toBeInTheDocument();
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
		const pick = screen.getByLabelText(UI.blockVariant) as HTMLSelectElement;
		expect(pick.value).toBe('centered');
		await fireEvent.change(pick, { target: { value: 'split' } });
		expect((value.sections[0].blocks[0] as { variant?: string }).variant).toBe('split');
		await fireEvent.change(pick, { target: { value: 'centered' } });
		expect('variant' in value.sections[0].blocks[0]).toBe(false);
	});

	it('sets and clears a section band', async () => {
		const value = reactive({ sections: [{ blocks: [] }] as { band?: 'muted'; blocks: never[] }[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const band = screen.getByLabelText(UI.sectionBand) as HTMLSelectElement;
		await fireEvent.change(band, { target: { value: 'muted' } });
		expect(value.sections[0].band).toBe('muted');
		await fireEvent.change(band, { target: { value: '' } });
		expect('band' in value.sections[0]).toBe(false);
	});

	it('has no layout picker for a one-layout block', () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		expect(screen.queryByLabelText(UI.blockVariant)).toBeNull();
	});
});
