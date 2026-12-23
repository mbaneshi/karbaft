import { describe, expect, it } from 'vitest';
import { choices, shift, type Week } from './logic';

const week: Week = {
	today: '2999-01-05',
	days: [],
	missed: [],
	posts: [
		{ id: 'a', title: 'پیش‌نویس', published: false },
		{ id: 'b', title: 'منتشرشده', published: true }
	],
	channel: true,
	handle: '@sample',
	bot: true
};

describe('week plan', () => {
	it('steps whole weeks across a year end', () => {
		expect(shift('2999-01-05', -7)).toBe('2998-12-29');
		expect(shift('2999-01-05', 7)).toBe('2999-01-12');
	});

	it('offers the website only what is not on it yet', () => {
		expect(choices(week, 'site').map((p) => p.id)).toEqual(['a']);
		expect(choices(week, 'bale').map((p) => p.id)).toEqual(['a', 'b']);
	});
});
