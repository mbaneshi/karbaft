import { describe, expect, it } from 'vitest';
import { entityPayload } from './entityPayload';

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
