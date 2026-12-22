import { describe, expect, it } from 'vitest';
import { emptyFor, entityPayload, settingsValue } from './entityPayload';

const schema = {
	required: ['title'],
	properties: {
		title: { type: 'string' },
		kind: { type: 'string', enum: ['a', 'b'] },
		qty: { type: 'integer', minimum: 1 },
		done: { type: 'boolean' }
	}
};

describe('entityPayload', () => {
	it('omits an untouched optional enum', () =>
		expect(entityPayload(schema, { title: 'x', kind: '', qty: 0, done: false })).not.toHaveProperty('kind'));
	it('omits an untouched optional number', () =>
		expect(entityPayload(schema, { title: 'x', kind: '', qty: 0, done: false })).not.toHaveProperty('qty'));
	it('omits an empty required string', () =>
		expect(entityPayload(schema, { title: '', done: false })).not.toHaveProperty('title'));
	it('keeps filled fields and booleans', () =>
		expect(entityPayload(schema, { title: 'x', kind: 'a', qty: 3, done: false })).toEqual({
			title: 'x',
			kind: 'a',
			qty: 3,
			done: false
		}));
	it('keeps an optional 0 that was in the loaded data', () =>
		expect(entityPayload(schema, { title: 'x', qty: 0 }, { qty: 0 })).toHaveProperty('qty', 0));
});

describe('entityPayload block docs', () => {
	it('drops empty strings inside block props but keeps real text and ZWNJ', () => {
		const sch = { properties: { doc: { 'x-widget': 'blocks' } } };
		const doc = {
			sections: [
				{ blocks: [{ id: 'b-1', type: 'hero', props: { title: 'می\u200Cخواهم', subtitle: '' } }] }
			]
		};
		expect(entityPayload(sch, { doc })).toEqual({
			doc: { sections: [{ blocks: [{ id: 'b-1', type: 'hero', props: { title: 'می\u200Cخواهم' } }] }] }
		});
	});
});

describe('settingsValue', () => {
	const chrome = {
		properties: {
			menu: { type: 'array', default: [] },
			footer_enamad_id: { type: ['string', 'null'], default: null },
			footer_credit_hidden: { type: 'boolean', default: false },
			note: { type: 'string' }
		}
	};
	it('gives a field the stored object lacks its schema default', () =>
		expect(settingsValue(chrome, { footer_enamad_id: '123456' })).toEqual({
			menu: [],
			footer_enamad_id: '123456',
			footer_credit_hidden: false,
			note: ''
		}));
	it('keeps stored values, nulls included', () =>
		expect(settingsValue(chrome, { footer_enamad_id: null, footer_credit_hidden: true })).toMatchObject({
			footer_enamad_id: null,
			footer_credit_hidden: true
		}));
	it('never shares a default between loads', () => {
		const a = settingsValue(chrome, {});
		(a.menu as unknown[]).push({});
		expect(settingsValue(chrome, {}).menu).toEqual([]);
	});
});

describe('emptyFor (UI primitives stage 3b)', () => {
	it('an object field starts as an empty object', () => {
		expect(emptyFor({ type: 'object', properties: {} })).toEqual({});
	});
	it('an optional choice starts as null, not an empty string', () => {
		expect(emptyFor({ type: ['string', 'null'], enum: ['a', null] })).toBeNull();
	});
	it('a colour that may be left out starts as null, a required one as an empty text', () => {
		expect(emptyFor({ type: ['string', 'null'], 'x-widget': 'color' })).toBeNull();
		expect(emptyFor({ type: 'string', 'x-widget': 'color' })).toBe('');
	});
});
