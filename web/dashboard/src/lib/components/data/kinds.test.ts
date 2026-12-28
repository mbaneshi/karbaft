import { describe, expect, it } from 'vitest';
import { showAmount } from '$lib/money';
import type { ObjectSchema } from '$lib/types';
import { choicesOf, pictureOf, showOf, wordsOf, type Show } from './kinds';
import { filterText, opsFor, type TableColumn } from './table';

/** A made-up record: nothing here is any module's. */
const root = {
	type: 'object',
	properties: {
		face: { type: 'string', 'x-widget': 'image' },
		shots: { type: 'array', items: { $ref: '#/$defs/Shot' } },
		fee: { anyOf: [{ type: 'integer' }, { type: 'null' }], 'x-money': true },
		room: { type: 'string', 'x-ref': 'room' },
		open: { type: 'boolean' },
		lit: { type: 'boolean', 'x-labels': { true: 'w.on', false: 'w.off' }, 'x-tones': { false: 'attention' } },
		note: { type: 'string' }
	},
	$defs: { Shot: { type: 'object', properties: { file: { type: 'string', 'x-widget': 'image_file' }, alt: { type: 'string' } } } }
} as unknown as ObjectSchema;
const show = (name: string) => showOf(root.properties![name], root, 'IRR', { 'w.on': 'on', 'w.off': 'off' });
const picture = (value: unknown, name: string) => pictureOf(value, show(name) as Show & { as: 'image' }, 96);

describe('column kinds', () => {
	it('come from the schema, and a plain field has none', () => {
		expect(show('face')?.as).toBe('image');
		expect(show('shots')).toEqual({ as: 'image', image: 'file', alt: 'alt' });
		expect(show('fee')?.as).toBe('money');
		expect(show('room')).toEqual({ as: 'reference', type: 'room' });
		expect(show('open')?.as).toBe('yesno');
		expect(show('note')).toBeUndefined();
	});

	it('take only a picture of the site itself', () => {
		expect(picture('/media/a', 'face')).toEqual({ src: '/media/a?w=96', alt: '' });
		expect(picture([{ file: 'f1', alt: 'x' }], 'shots')).toEqual({ src: '/media/f1?w=96', alt: 'x' });
		for (const foreign of ['https://example.org/a.png', '//example.org/a.png', 'data:image/png;base64,AA', '', null]) {
			expect(picture(foreign, 'face'), String(foreign)).toBeNull();
		}
	});

	it('name money, a referenced row and a yes or no', () => {
		expect(wordsOf(5000, show('fee')!)).toBe(showAmount(5000, 'IRR', 'rial'));
		const room: Show = { as: 'reference', type: 'room', titles: { r1: 'one' } };
		expect(wordsOf('r1', room)).toBe('one');
		expect(wordsOf('gone', room)).toBe('gone');
		expect(wordsOf('r1', { as: 'reference', type: 'room' })).toBe('');
		expect(wordsOf(false, show('lit')!)).toBe('off');
		expect(show('lit')).toMatchObject({ yes: { tone: 'neutral' }, no: { tone: 'warning' } });
		expect(wordsOf(0, { as: 'money', currency: 'IRR', zero: 'ask' })).toBe('ask');
	});

	it('filter by the title and the name, chosen and not typed', () => {
		const column: TableColumn = { key: 'data.room', label: 'Room', kind: 'text', show: { as: 'reference', type: 'room', titles: { r1: 'one' } } };
		expect(choicesOf(column)).toEqual([{ value: 'r1', label: 'one' }]);
		expect(opsFor(column)).not.toContain('contains');
		expect(filterText({ column: 'data.room', op: 'eq', value: 'r1' }, column)).toContain('one');
		expect(opsFor({ ...column, show: show('face') })).toEqual(['is_null', 'not_null']);
	});
});
