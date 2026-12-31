import { describe, expect, it } from 'vitest';
import file from '../../../../../../crates/modules/crm/src/sales_numbers_cases.json';
import { answer, type Case } from './answer';

// The server's test reads the same file (`sales_numbers.rs`): old answer in the
// browser and new answer in Rust on the same made-up data.
describe('sales numbers: the browser and the server give one answer', () => {
	const now = new Date(file.now);
	for (const c of file.cases as unknown as (Case & { expect: Record<string, unknown> })[])
		it(c.name, () => expect(answer(c, now, file.tz)).toEqual(c.expect));
});
