import { describe, expect, it } from 'vitest';
import { enumOptions, isShown, orderedFields } from './schemaFields';
import type { ObjectSchema } from './types';

describe('schema form annotations', () => {
	const schema: ObjectSchema = {
		'x-order': ['b', 'a'],
		properties: {
			a: { type: 'string' },
			b: { type: 'string' },
			c: { type: 'string' },
			version: { type: 'integer', 'x-hidden': true }
		}
	};

	it('orders by x-order, unlisted fields after by name, hidden left out', () => {
		expect(orderedFields(schema).map(([k]) => k)).toEqual(['b', 'a', 'c']);
	});

	it('without x-order keeps name order', () => {
		expect(orderedFields({ properties: { z: {}, y: {} } }).map(([k]) => k)).toEqual(['y', 'z']);
	});

	it('x-show-when shows a field only while the other field matches', () => {
		const f = { 'x-show-when': { preset: 'custom' } };
		expect(isShown(f, { preset: 'custom' })).toBe(true);
		expect(isShown(f, { preset: 'orosi' })).toBe(false);
		expect(isShown({}, {})).toBe(true);
	});

	it('enum options carry the Persian labels; a missing label never shows the raw value', () => {
		expect(enumOptions({ enum: ['compact', 'comfortable'], 'x-labels': ['جمع‌وجور', 'راحت'] })).toEqual([
			{ value: 'compact', label: 'جمع‌وجور' },
			{ value: 'comfortable', label: 'راحت' }
		]);
		expect(enumOptions({ enum: ['x', 1] }).map((o) => o.label)).toEqual(['—', '—']);
		expect(enumOptions({ enum: [1] })[0].value).toBe('1');
	});
});
