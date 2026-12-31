import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Blocks from './Blocks.svelte';
import { fieldMessage } from '$lib/messages';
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
		expect(screen.getByRole('heading', { name: /^بخش ۳/ })).toBeInTheDocument();
		expect(screen.queryByText(/بخش 3/)).toBeNull();
	});

	it('lists several sections closed, opens one at a time and keeps what was typed', async () => {
		const value = reactive({
			sections: [
				{ blocks: [{ id: 'a', type: 'text', props: { markdown: 'سلام' } }] },
				{ blocks: [{ id: 'b', type: 'text', props: { markdown: 'خدمات ما' } }] }
			]
		});
		const { container } = render(Blocks, { id: 'f-doc', label: 'محتوا', field, value });
		const body = (i: number) => container.querySelector<HTMLElement>(`#f-doc-section${i}-body`)!;
		expect([body(0).hidden, body(1).hidden]).toEqual([true, true]);
		const line = (n: string) => screen.getByRole('button', { name: new RegExp(`^بخش ${n}`) });
		expect(line('۲').textContent).toContain('خدمات ما');
		await fireEvent.click(line('۱'));
		expect([body(0).hidden, body(1).hidden]).toEqual([false, true]);
		await fireEvent.input(screen.getByDisplayValue('سلام'), { target: { value: 'درود' } });
		await fireEvent.click(line('۲'));
		expect([body(0).hidden, body(1).hidden]).toEqual([true, false]);
		expect(value.sections[0].blocks[0].props.markdown).toBe('درود');
	});

	it('opens a section that has an error, and the only section of a page', () => {
		const two = reactive({ sections: [{ blocks: [] }, { blocks: [] }] });
		const { container } = render(Blocks, { id: 'f-doc', label: 'محتوا', field, value: two, errorCodes: { '/sections/1/blocks/0/type': 'block.unknown' } });
		expect([...container.querySelectorAll<HTMLElement>('.body')].map((b) => b.hidden)).toEqual([true, false]);
		const one = render(Blocks, { id: 'f-one', label: 'محتوا', field, value: reactive({ sections: [{ blocks: [] }] }) });
		expect(one.container.querySelector<HTMLElement>('.body')!.hidden).toBe(false);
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

describe('section and block style (UI primitives stage 3b)', () => {
	const steps = ['0', '2xs', 'xs', 's', 'm', 'l', 'xl', '2xl', '3xl'];
	const choice = (label: string, values: string[]) => ({
		type: ['string', 'null'],
		enum: [...values, null],
		'x-label': label,
		'x-labels': [...values, 'پیش‌فرض']
	});
	const xStyle = {
		section: {
			type: 'object',
			'x-order': ['surface', 'space_block', 'gap', 'width', 'hide_below', 'hide_from'],
			properties: {
				surface: choice('رنگ زمینه', ['light', 'muted', 'brand', 'inverse']),
				space_block: choice('فاصلهٔ بالا و پایین', ['tight', 'normal', 'loose']),
				gap: choice('فاصلهٔ میان بلوک‌ها', steps),
				width: choice('پهنای محتوا', ['narrow']),
				hide_below: choice('پنهان در صفحه‌های کوچک‌تر از', ['small', 'tablet', 'desktop']),
				hide_from: choice('پنهان از این اندازه به بالا', ['small', 'tablet', 'desktop'])
			}
		},
		block: {
			type: 'object',
			'x-order': ['space_after', 'hide_below', 'hide_from'],
			properties: {
				space_after: choice('فاصلهٔ پس از بلوک', steps),
				hide_below: choice('پنهان در صفحه‌های کوچک‌تر از', ['small', 'tablet', 'desktop']),
				hide_from: choice('پنهان از این اندازه به بالا', ['small', 'tablet', 'desktop'])
			}
		}
	};
	const styled = { ...field, 'x-style': xStyle };

	/** Opens the select labelled `label` (inside `within`) and picks the option `name`. */
	async function choose(label: string, name: string, at = 0) {
		const trigger = screen.getAllByRole('combobox', { name: new RegExp(label) })[at];
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
		const option = await screen.findByRole('option', { name });
		await fireEvent.pointerDown(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.click(option);
	}

	it('a section gap is set from the section style form', async () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] }] as Record<string, unknown>[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
		const fold = screen.getByText(UI.sectionStyle).closest('details')!;
		expect(fold.open).toBe(false);
		await fireEvent.click(screen.getByText(UI.sectionStyle));
		await choose('فاصلهٔ میان بلوک‌ها', 'm');
		expect(value.sections[0].gap).toBe('m');
		await choose('فاصلهٔ میان بلوک‌ها', 'پیش‌فرض');
		expect('gap' in value.sections[0]).toBe(false);
	});

	it("a section's width may be full (gap G1), and is removed when cleared", async () => {
		// The form as a server with the step serves it: one more choice beside the narrow one.
		const width = {
			type: ['string', 'null'],
			enum: ['narrow', 'full', null],
			'x-label': 'پهنای محتوا',
			'x-labels': ['باریک، برای خواندن', 'تمام پهنا، لبه تا لبه', 'پیش‌فرض']
		};
		const section = { ...xStyle.section, properties: { ...xStyle.section.properties, width } };
		const wide = { ...field, 'x-style': { ...xStyle, section } };
		const value = reactive({ sections: [{ band: 'muted', blocks: [block('b-aaaaaaaa', 'text', {})] }] as Record<string, unknown>[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: wide, value: value as never });
		await choose('پهنای محتوا', 'تمام پهنا، لبه تا لبه');
		expect(value.sections[0]).toMatchObject({ band: 'muted', width: 'full' });
		await choose('پهنای محتوا', 'باریک، برای خواندن');
		expect(value.sections[0].width).toBe('narrow');
		await choose('پهنای محتوا', 'پیش‌فرض');
		expect('width' in value.sections[0]).toBe(false);
		expect(value.sections[0].band).toBe('muted');
	});

	it('opening and closing a style form changes nothing', async () => {
		const before = { sections: [{ band: 'muted', spacing: 'loose', gap: 's', blocks: [block('b-aaaaaaaa', 'text', { markdown: 'متن' })] }] };
		const value = reactive(structuredClone(before));
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
		for (const name of [UI.sectionStyle, UI.blockStyle]) {
			const summary = screen.getByText(name);
			await fireEvent.click(summary);
			await fireEvent.click(summary);
		}
		expect(JSON.parse(JSON.stringify(value))).toEqual(before);
		// A section that holds a style shows its fold open; the block's stays closed.
		expect(screen.getByText(UI.sectionStyle).closest('details')!.open).toBe(true);
		expect(screen.getByText(UI.blockStyle).closest('details')!.open).toBe(false);
	});

	// Steps on a node (#670 package 1): the forms as a server with the steps serves them.
	const sizes = ['sm', 'md', 'lg', 'xl', '2xl', 'display'];
	const sizeNames = ['نوشتهٔ کوچک', 'نوشتهٔ معمولی', 'نوشتهٔ درشت', 'عنوان میانی', 'عنوان بزرگ', 'بزرگ‌ترین عنوان'];
	const sized = {
		type: 'object',
		'x-order': ['space_after', 'hide_below', 'hide_from', 'size'],
		properties: {
			...xStyle.block.properties,
			size: { type: ['string', 'null'], enum: [...sizes, null], 'x-label': 'اندازهٔ نوشته', 'x-labels': [...sizeNames, 'پیش‌فرض'] }
		}
	};
	const surface = {
		type: ['string', 'null'],
		enum: ['light', 'muted', 'brand', 'inverse', 'tone-1', 'tone-2', 'blend-1', null],
		'x-label': 'رنگ زمینه',
		'x-labels': ['روشن', 'ملایم', 'رنگ برند', 'معکوس', 'رنگ ۱', 'رنگ ۲', 'آمیزهٔ ۱', 'پیش‌فرض']
	};
	const heading: BlockDef = { type: 'heading', label: 'تیتر', group: 'content', schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'نوشته' } } } };
	const stepped = {
		...field,
		'x-blocks': [...field['x-blocks'], heading],
		'x-style': { ...xStyle, heading: sized, section: { ...xStyle.section, properties: { ...xStyle.section.properties, surface } } }
	};

	it("a heading's look fold offers its size", async () => {
		const value = reactive({ sections: [{ blocks: [block('h-aaaaaaaa', 'heading', { text: 'تیتر' }), block('b-aaaaaaaa', 'text', {})] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: stepped, value: value as never });
		await choose('اندازهٔ نوشته', 'عنوان بزرگ');
		expect(value.sections[0].blocks[0].style).toEqual({ size: '2xl' });
		await choose('اندازهٔ نوشته', 'پیش‌فرض');
		expect('style' in value.sections[0].blocks[0]).toBe(false);
		// It sits beside the keys every block has, and each is written alone.
		await choose('اندازهٔ نوشته', 'نوشتهٔ درشت');
		await choose('فاصلهٔ پس از بلوک', 'l', 0);
		expect(value.sections[0].blocks[0].style).toEqual({ size: 'lg', space_after: 'l' });
		// A text block has no size: one select only, the heading's.
		expect(screen.getAllByRole('combobox', { name: /اندازهٔ نوشته/ })).toHaveLength(1);
		expect('style' in value.sections[0].blocks[1]).toBe(false);
	});

	it('a badge shows its fill and its look fold', async () => {
		const fill = { type: 'string', enum: ['full', 'half', 'outline'], default: 'full', 'x-label': 'پرشدگی', 'x-labels': ['پر', 'نیمه', 'دورخط'] };
		const badge: BlockDef = { type: 'badge', label: 'نشان', group: 'content', schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'متن' }, fill } } };
		const look = { ...sized, 'x-order': [...sized['x-order'], 'surface'], properties: { ...sized.properties, surface } };
		const badged = { ...stepped, 'x-blocks': [...stepped['x-blocks'], badge], 'x-style': { ...stepped['x-style'], badge: look } };
		const value = reactive({ sections: [{ blocks: [block('n-aaaaaaaa', 'badge', { text: 'نو' })] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: badged, value: value as never });
		await choose('پرشدگی', 'نیمه');
		expect(value.sections[0].blocks[0].props).toEqual({ text: 'نو', fill: 'half' });
		await choose('اندازهٔ نوشته', 'عنوان بزرگ');
		// The section's swatch select has the same label; the badge's own is the last.
		const all = screen.getAllByRole('combobox', { name: /رنگ زمینه/ });
		await choose('رنگ زمینه', 'رنگ ۱', all.length - 1);
		expect(value.sections[0].blocks[0].style).toEqual({ size: '2xl', surface: 'tone-1' });
	});

	it('a block type that is only kept is edited where it is stored, and the picker does not offer it', async () => {
		const fill = { type: 'string', enum: ['full', 'half', 'outline'], default: 'full', 'x-label': 'پرشدگی', 'x-labels': ['پر', 'نیمه', 'دورخط'] };
		const badge: BlockDef = { type: 'badge', label: 'نشان', group: 'content', schema: { type: 'object', properties: { text: { type: 'string', 'x-label': 'متن' }, fill } } };
		// As the server sends it while the look is only read: apart from the offered blocks.
		const kept = { ...stepped, 'x-blocks-kept': [badge] };
		const value = reactive({ sections: [{ blocks: [block('n-aaaaaaaa', 'badge', { text: 'نو' })] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: kept, value: value as never });
		// The editor reads the kept list: the stored badge has its form.
		await choose('پرشدگی', 'نیمه');
		expect(value.sections[0].blocks[0].props).toEqual({ text: 'نو', fill: 'half' });
		// And it adds none: the picker offers the heading and not the badge.
		await fireEvent.click(screen.getAllByRole('button', { name: new RegExp(UI.addBlockHere) })[0]);
		const dialog = await screen.findByRole('dialog');
		expect(within(dialog).getByRole('button', { name: /تیتر/ })).toBeInTheDocument();
		expect(within(dialog).queryByRole('button', { name: /نشان/ })).toBeNull();
	});

	it('a section takes a palette step from its fold and a swatch replaces it', async () => {
		const value = reactive({ sections: [{ band: 'muted', gap: 's', blocks: [block('b-aaaaaaaa', 'text', {})] }] as Record<string, unknown>[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: stepped, value: value as never });
		const swatch = (name: string) => screen.getByRole('radio', { name }) as HTMLInputElement;
		expect(swatch(UI.bandMuted).checked).toBe(true);
		await choose(UI.paletteSurface, 'آمیزهٔ ۱');
		expect(value.sections[0]).toMatchObject({ band: 'blend-1', gap: 's' });
		// Choosing a palette step clears the swatches.
		for (const name of [UI.bandNone, UI.bandLight, UI.bandMuted, UI.bandBrand, UI.bandInverse]) expect(swatch(name).checked).toBe(false);
		// The select offers the palette only: a band is a swatch.
		const trigger = screen.getByRole('combobox', { name: new RegExp(UI.paletteSurface) });
		expect(trigger).toHaveTextContent('آمیزهٔ ۱');
		// Choosing a swatch clears the palette step.
		await fireEvent.click(swatch(UI.bandBrand));
		expect(value.sections[0]).toMatchObject({ band: 'brand', gap: 's' });
		expect(screen.getByRole('combobox', { name: new RegExp(UI.paletteSurface) })).not.toHaveTextContent('آمیزهٔ ۱');
		// Clearing the select leaves a band alone, and removes a palette step.
		await choose(UI.paletteSurface, 'رنگ ۲');
		expect(value.sections[0].band).toBe('tone-2');
		await choose(UI.paletteSurface, 'پیش‌فرض');
		expect('band' in value.sections[0]).toBe(false);
		expect(value.sections[0].gap).toBe('s');
	});

	it('a server without palette steps shows no palette select', () => {
		const value = reactive({ sections: [{ band: 'muted', blocks: [block('b-aaaaaaaa', 'text', {})] }] as Record<string, unknown>[] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
		expect(screen.queryByRole('combobox', { name: new RegExp(UI.paletteSurface) })).toBeNull();
	});

	it('a block with a style key this version does not know shows a note', () => {
		const blocks = [
			{ ...block('h-aaaaaaaa', 'heading', { text: 'تیتر' }), style: { size: 'lg', glow: 'soft' } },
			{ ...block('h-bbbbbbbb', 'heading', { text: 'تیتر' }), style: { size: '9xl' } },
			{ ...block('h-cccccccc', 'heading', { text: 'تیتر' }), style: { size: 'lg', space_after: 'l' } },
			block('b-aaaaaaaa', 'text', {})
		];
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: stepped, value: reactive({ sections: [{ blocks }] }) as never });
		expect(screen.getAllByText(UI.unreadStyle)).toHaveLength(2);
		const cards = screen.getAllByRole('group', { name: 'تیتر' });
		expect(within(cards[0]).queryByText(UI.unreadStyle)).not.toBeNull();
		expect(within(cards[2]).queryByText(UI.unreadStyle)).toBeNull();
	});

	it('a block style is written under style and removed when cleared', async () => {
		const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
		await fireEvent.click(screen.getByText(UI.blockStyle));
		await choose('فاصلهٔ پس از بلوک', 'l');
		expect(value.sections[0].blocks[0].style).toEqual({ space_after: 'l' });
		await choose('فاصلهٔ پس از بلوک', 'پیش‌فرض');
		expect('style' in value.sections[0].blocks[0]).toBe(false);
	});

	describe('motion (UI primitives stage 6a)', () => {
		const labelled = (label: string, values: string[], labels: string[]) => ({
			type: ['string', 'null'],
			enum: [...values, null],
			'x-label': label,
			'x-labels': [...labels, 'پیش‌فرض']
		});
		/** As `choose`, with the option looked up in the list this select opened (a closed list may linger). */
		async function pick(label: string, name: string) {
			const trigger = screen.getByRole('combobox', { name: new RegExp(label) });
			await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
			await fireEvent.pointerUp(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
			const list = document.getElementById(trigger.getAttribute('aria-controls') ?? '');
			const option = list ? await within(list).findByRole('option', { name }) : await screen.findByRole('option', { name });
			await fireEvent.pointerDown(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
			await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
			await fireEvent.click(option);
		}
		const moving = {
			...field,
			'x-style': {
				...xStyle,
				motion: {
					type: 'object',
					'x-order': ['enter', 'hover'],
					properties: {
						enter: labelled('ورود به دید', ['fade', 'rise', 'zoom'], ['پیدا شدن', 'بالا آمدن', 'بزرگ شدن']),
						hover: labelled('زیر نشانگر', ['lift', 'glow'], ['برخاستن', 'درخشش'])
					}
				}
			}
		};

		it("a block's motion fold writes enter and hover", async () => {
			const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] as Record<string, unknown>[] }] });
			render(Blocks, { id: 'f-doc', label: 'محتوا', field: moving, value: value as never });
			await fireEvent.click(screen.getByText(UI.blockMotion));
			await pick('ورود به دید', 'بالا آمدن');
			expect(value.sections[0].blocks[0].style).toEqual({ enter: 'rise' });
			await pick('زیر نشانگر', 'برخاستن');
			expect(value.sections[0].blocks[0].style).toEqual({ enter: 'rise', hover: 'lift' });
			await pick('ورود به دید', 'پیش‌فرض');
			expect(value.sections[0].blocks[0].style).toEqual({ hover: 'lift' });
			await pick('زیر نشانگر', 'پیش‌فرض');
			expect('style' in value.sections[0].blocks[0]).toBe(false);
		});

		it('the motion fold is closed when the block has no motion', () => {
			const value = reactive({
				sections: [{ blocks: [block('b-aaaaaaaa', 'text', {}), { ...block('b-bbbbbbbb', 'text', {}), style: { hover: 'lift' } }] }]
			});
			render(Blocks, { id: 'f-doc', label: 'محتوا', field: moving, value: value as never });
			const folds = screen.getAllByText(UI.blockMotion).map((s) => s.closest('details')!);
			expect(folds.map((d) => d.open)).toEqual([false, true]);
			// The block look fold stays closed: motion is not a look key.
			const looks = screen.getAllByText(UI.blockStyle).map((s) => s.closest('details')!);
			expect(looks.map((d) => d.open)).toEqual([false, false]);
		});

		it('a stored place setting with no control is shown as kept, and can only be removed', async () => {
			const kept = { ...styled, 'x-style-kept': ['span', 'span_rows', 'stay'] };
			const value = reactive({
				sections: [{ blocks: [{ ...block('b-aaaaaaaa', 'text', {}), style: { span: '2', stay: 'on', hide_from: 'desktop' } } as Record<string, unknown>] }]
			});
			render(Blocks, { id: 'f-doc', label: 'محتوا', field: kept, value: value as never });
			expect(screen.getByText(UI.keptPlace)).toBeInTheDocument();
			expect(screen.queryByText(UI.blockPlace)).toBeNull();
			expect(screen.queryByText(UI.unreadStyle)).toBeNull();
			expect(value.sections[0].blocks[0].style).toEqual({ span: '2', stay: 'on', hide_from: 'desktop' });
			await fireEvent.click(screen.getByRole('button', { name: UI.removeKeptPlace }));
			expect(value.sections[0].blocks[0].style).toEqual({ hide_from: 'desktop' });
		});

		it('an older server without a motion form shows no motion fold', () => {
			const value = reactive({ sections: [{ blocks: [block('b-aaaaaaaa', 'text', {})] }] });
			render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
			expect(screen.queryByText(UI.blockMotion)).toBeNull();
		});
	});

	it('the section form has no surface (the swatches) and shows spacing', () => {
		const value = reactive({ sections: [{ spacing: 'tight', blocks: [] as never[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: styled, value: value as never });
		expect(screen.queryByRole('combobox', { name: /رنگ زمینه/ })).toBeNull();
		expect(screen.getByRole('combobox', { name: /فاصلهٔ بالا و پایین/ })).toHaveTextContent('tight');
	});
});

describe('data form (UI primitives stage 4a)', () => {
	const xSources = [
		{ name: 'shop.products', label: 'کالاهای فروشگاه', filters: ['category'], max_limit: 24 },
		{ name: 'site.posts', label: 'نوشته‌های وبلاگ', filters: [], max_limit: 12 }
	];
	const products: BlockDef = {
		type: 'shop_products',
		label: 'کالاهای فروشگاه',
		group: 'shop',
		schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان بالای فهرست' } } },
		reads: { source: 'shop.products', limit_prop: 'limit', default_limit: 6, where_props: [['category', 'category']] }
	};
	const bound = { ...field, 'x-blocks': [...field['x-blocks'], products], 'x-sources': xSources };

	it('a reading block has a closed data form that writes bind', async () => {
		const value = reactive({ sections: [{ blocks: [block('g-aaaaaaaa', 'shop_products', {})] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: bound, value: value as never });
		const fold = screen.getByText(UI.bindData).closest('details')!;
		expect(fold.open).toBe(false);
		await fireEvent.click(screen.getByText(UI.bindData));
		await fireEvent.input(screen.getByLabelText(UI.bindLimit), { target: { value: '2' } });
		expect(value.sections[0].blocks[0].bind).toEqual({ from: 'shop.products', limit: 2 });
		await fireEvent.input(screen.getByLabelText(/دسته/), { target: { value: 'phones' } });
		expect(value.sections[0].blocks[0].bind).toEqual({ from: 'shop.products', where: { category: 'phones' }, limit: 2 });
		await fireEvent.input(screen.getByLabelText(/دسته/), { target: { value: '' } });
		await fireEvent.input(screen.getByLabelText(UI.bindLimit), { target: { value: '' } });
		expect('bind' in value.sections[0].blocks[0]).toBe(false);
	});

	it('opening and closing the data form changes nothing', async () => {
		const before = {
			sections: [
				{
					blocks: [
						{ ...block('g-aaaaaaaa', 'shop_products', { title: 'کالاها' }), bind: { from: 'shop.products' } },
						{ ...block('g-bbbbbbbb', 'shop_products', { title: 'تازه‌ها' }), bind: { from: 'shop.products', limit: 3 } }
					]
				}
			]
		};
		const value = reactive(structuredClone(before));
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: bound, value: value as never });
		for (const summary of screen.getAllByText(UI.bindData)) {
			await fireEvent.click(summary);
			await fireEvent.click(summary);
		}
		expect(JSON.parse(JSON.stringify(value))).toEqual(before);
	});

	it('a block that does not read has no data form', () => {
		const value = reactive({ sections: [{ blocks: [block('t-aaaaaaaa', 'text', {})] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: bound, value: value as never });
		expect(screen.queryByText(UI.bindData)).toBeNull();
	});
});

describe('action form (UI primitives stage 4b)', () => {
	const xActions = [
		{ command: 'lead.intake', label: 'سرنخ' },
		{ command: 'shop_request.intake', label: 'درخواست خرید' }
	];
	const form: BlockDef = {
		type: 'form',
		label: 'فرم',
		group: 'contact',
		schema: { type: 'object', properties: { target: { type: 'string', 'x-label': 'مقصد' } } },
		acts: { target_prop: 'target', posts: ['name', 'phone', 'message', 'consent'], consent_variants: ['compact'] }
	};
	const acting = { ...field, 'x-blocks': [...field['x-blocks'], form], 'x-actions': xActions };

	async function choose(label: string, name: string) {
		const trigger = screen.getByRole('combobox', { name: new RegExp(label) });
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: 'mouse', pointerId: 1 });
		const option = await screen.findByRole('option', { name });
		await fireEvent.pointerDown(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse', pointerId: 1 });
		await fireEvent.click(option);
	}

	it('a form has a closed action form that writes on.submit.command', async () => {
		const value = reactive({ sections: [{ blocks: [block('f-aaaaaaaa', 'form', { target: 'lead' })] as Record<string, unknown>[] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: acting, value: value as never });
		const fold = screen.getByText(UI.actForm).closest('details')!;
		expect(fold.open).toBe(false);
		await fireEvent.click(screen.getByText(UI.actForm));
		await choose(UI.actCommand, 'سرنخ');
		expect(value.sections[0].blocks[0].on).toEqual({ submit: { command: 'lead.intake' } });
		// Only the form's own record is offered.
		expect(screen.queryByRole('option', { name: 'درخواست خرید' })).toBeNull();
		await choose(UI.actCommand, UI.actDefault);
		expect('on' in value.sections[0].blocks[0]).toBe(false);
	});

	it('the editor keeps an input it did not write', async () => {
		const on = { submit: { command: 'lead.intake', input: { name: '{{form.name}}', phone: '{{form.phone}}' } } };
		const before = { sections: [{ blocks: [{ ...block('f-aaaaaaaa', 'form', { target: 'lead' }), on }] }] };
		const value = reactive(structuredClone(before));
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: acting, value: value as never });
		const summary = screen.getByText(UI.actForm);
		await fireEvent.click(summary);
		const rows = screen.getByRole('list', { name: UI.actInput });
		expect(rows).toHaveTextContent('name');
		expect(rows).toHaveTextContent('{{form.phone}}');
		await fireEvent.click(summary);
		expect(JSON.parse(JSON.stringify(value))).toEqual(before);
	});

	it('a block that does not act has no action form', () => {
		const value = reactive({ sections: [{ blocks: [block('t-aaaaaaaa', 'text', {})] }] });
		render(Blocks, { id: 'f-doc', label: 'محتوا', field: acting, value: value as never });
		expect(screen.queryByText(UI.actForm)).toBeNull();
	});

	it('says on the box what a save refused in its looks or its action', () => {
		const value = reactive({ sections: [{ blocks: [block('a', 'text'), block('b', 'text')] }] });
		const { container } = render(Blocks, {
			id: 'f-doc',
			label: 'محتوا',
			field,
			value,
			errorCodes: { '/sections/0/blocks/1/style/width': 'style.value', '/sections/0/blocks/1/on': 'node.on' }
		});
		const alerts = screen.getAllByRole('alert').map((a) => a.textContent);
		expect(alerts).toEqual([fieldMessage('style.value'), fieldMessage('node.on')]);
		expect(container.querySelectorAll('[role="alert"]')).toHaveLength(2);
	});
});
