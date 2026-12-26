import { describe, expect, it } from 'vitest';
import { inEnglish } from './serverNames';

const NAMES = {
	'نام': 'Name',
	'روشن': 'On',
	'پزشک': 'Doctor',
	'جست‌وجو در «{}»': 'Search "{}"',
	'درخواست «{=}» از بیرون: {=}': 'Outside request from "{=}": {=}',
	'به‌روزرسانی «{=}» به نسخهٔ {} در {} صفحه': 'Update "{=}" to version {} on {} pages'
};

describe('server names in English', () => {
	it('translates what a screen shows and leaves stored values', () => {
		const served = {
			label: 'نام',
			schema: { properties: { title: { type: 'string', enum: ['نام'], default: 'نام', 'x-label': 'نام', 'x-labels': { نام: 'روشن' } } } }
		};
		expect(inEnglish(served, NAMES)).toEqual({
			label: 'Name',
			schema: { properties: { title: { type: 'string', enum: ['نام'], default: 'نام', 'x-label': 'Name', 'x-labels': { نام: 'On' } } } }
		});
	});

	it('translates every text of a sample', () => {
		expect(inEnglish({ fixtures: [{ body: 'نام', rows: [{ days: 'روشن' }] }] }, NAMES)).toEqual({ fixtures: [{ body: 'Name', rows: [{ days: 'On' }] }] });
	});

	it("leaves a sample in Persian when told to, and still translates the screen's words", () => {
		const served = { label: 'نام', fixtures: [{ title: 'نام', body: 'روشن' }] };
		expect(inEnglish(served, NAMES, false)).toEqual({ label: 'Name', fixtures: [{ title: 'نام', body: 'روشن' }] });
	});

	it('translates a composed sentence and keeps a typed name as typed', () => {
		expect(inEnglish([{ label: 'جست‌وجو در «پزشک»' }], NAMES)).toEqual([{ label: 'Search "Doctor"' }]);
		expect(inEnglish({ title: 'درخواست «نام» از بیرون: x.create' }, NAMES)).toEqual({ title: 'Outside request from "نام": x.create' });
		expect(inEnglish({ label: 'به‌روزرسانی «نام» به نسخهٔ ۲ در ۳ صفحه' }, NAMES)).toEqual({ label: 'Update "نام" to version 2 on 3 pages' });
	});

	it('leaves a text it does not know', () => {
		expect(inEnglish({ label: 'چیز دیگر', text: 'constructor' }, NAMES)).toEqual({ label: 'چیز دیگر', text: 'constructor' });
	});
});
