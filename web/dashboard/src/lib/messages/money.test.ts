import { describe, expect, it } from 'vitest';
import { Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
import { MONEY } from './money';

describe('a rial-only action refused on a site that is not rial', () => {
	it('is told in one plain sentence, whatever the status, never the server\'s English', () => {
		const p = new Problem({
			status: 422,
			title: 'Validation failed',
			detail: 'this is open only on a site that counts in rial',
			code: 'validation.failed',
			error_codes: { '': 'currency_closed' }
		});
		expect(problemMessage(p)).toBe(MONEY.closed);
		expect(problemMessage(p)).not.toContain('this is open only');
	});
});
