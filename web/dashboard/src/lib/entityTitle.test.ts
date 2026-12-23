import { describe, expect, it } from 'vitest';
import { rowTitle } from './entityTitle';

const rule = {
	type: 'availability_rule',
	label: 'ساعت کاری',
	label_plural: 'ساعت‌های کاری',
	title_field: 'weekday',
	schema: { properties: { weekday: { type: 'string', enum: ['sat', 'wed'], 'x-labels': ['شنبه', 'چهارشنبه'] } } }
} as never;

describe('rowTitle', () => {
	it('names a choice by its Persian label', () => {
		expect(rowTitle(rule, { weekday: 'wed' })).toBe('چهارشنبه');
	});

	it('keeps a value without a label, and says nothing for an empty one', () => {
		expect(rowTitle(rule, { weekday: 'fri' })).toBe('fri');
		expect(rowTitle(rule, { weekday: '' })).toBeNull();
		expect(rowTitle(null, { weekday: 'wed' })).toBeNull();
	});
});
