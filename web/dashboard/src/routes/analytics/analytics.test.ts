import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));

import { load } from './+page';

describe('analytics', () => {
	it('redirects to Bazdid', () => {
		try {
			load();
			expect.unreachable();
		} catch (e) {
			expect(e).toMatchObject({ status: 307, location: '/admin/bazdid' });
		}
	});
});
