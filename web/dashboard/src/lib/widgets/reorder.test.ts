import { describe, expect, it } from 'vitest';
import { dropIndex, reorder } from './reorder';

describe('reorder', () => {
	it('moves an item forward and back without changing its input', () => {
		const list = ['a', 'b', 'c', 'd'];
		expect(reorder(list, 0, 2)).toEqual(['b', 'c', 'a', 'd']);
		expect(reorder(list, 3, 1)).toEqual(['a', 'd', 'b', 'c']);
		expect(list).toEqual(['a', 'b', 'c', 'd']);
	});

	it('ignores a move to the same place or out of range', () => {
		const list = ['a', 'b', 'c'];
		for (const [from, to] of [[1, 1], [-1, 1], [0, 3], [3, 0], [0, -2]]) expect(reorder(list, from, to)).toEqual(list);
	});
});

describe('dropIndex', () => {
	const rects = [0, 100, 200].map((top) => ({ top, height: 90 }));
	it('is the number of items whose middle is above the pointer', () => {
		expect(dropIndex(rects, -20)).toBe(0);
		expect(dropIndex(rects, 40)).toBe(0);
		expect(dropIndex(rects, 60)).toBe(1);
		expect(dropIndex(rects, 160)).toBe(2);
		expect(dropIndex(rects, 900)).toBe(3);
	});
});
