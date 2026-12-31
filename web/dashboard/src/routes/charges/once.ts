import { once } from '$lib/once';
import { run } from './logic';

/**
 * Writes money once (`$lib/once`). `about` is whose money it is: a lease, a building.
 *
 * The server's "again" means that this time nothing was written, so it is always
 * said (`Earlier`), never taken for "done": the same money can be meant twice.
 * The id is gone by then, and the next try writes.
 *
 * `many`: different ones follow each other under one `about` (a building's
 * expenses), so a notice is about the amount too.
 */
export const runOnce = <T extends { again?: boolean } | undefined>(name: string, about: string, input: Record<string, unknown>, many = false): Promise<T> =>
	once<T>(name, about, (request_id) => run<T>(name, { ...input, request_id }), {
		conflict: 'reused',
		mine: (got) => !got?.again,
		of: many ? String(input.amount_rial) : undefined
	});
