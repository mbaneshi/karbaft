import { describe, expect, it } from 'vitest';
import { headingFaults } from './headingOrder';

const page = (...levels: number[]) => levels.map((l) => `<h${l}>x</h${l}>`).join('');

describe('headingFaults', () => {
	it('says nothing about levels that go down one at a time, or back up', () => {
		expect(headingFaults(page(1, 2, 3, 3, 2, 3))).toEqual({ skip: null, mains: null });
	});

	it('names the first skipped level', () => {
		expect(headingFaults(page(1, 3, 2, 4)).skip).toEqual([1, 3]);
	});

	it('counts main headings only when there is more than one', () => {
		expect(headingFaults(page(1, 2, 1)).mains).toBe(2);
		expect(headingFaults(page(2, 2)).mains).toBeNull();
	});

	it('does not ask for a main heading', () => {
		expect(headingFaults(page(2, 3))).toEqual({ skip: null, mains: null });
	});
});
