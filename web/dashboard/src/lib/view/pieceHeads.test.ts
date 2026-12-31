/**
 * A page's head is the frame's: a document says it with `view-head`, so the
 * assistant, the pictures and the order of a page have one place for it. A
 * piece that draws a head of its own is an exception, by name. Daftar's two
 * are here because what their head shows hangs on a right; the day
 * `view-action` can hide itself without it, both go to their documents.
 */
import { describe, expect, it } from 'vitest';

const PIECES = import.meta.glob('./*.svelte', { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;

describe('a page head belongs to the frame', () => {
	it('two pieces draw their own, by name, and no third', () => {
		const own = Object.entries(PIECES)
			.filter(([file, code]) => file !== './ViewHead.svelte' && /PageHeader|<h1[\s>]/.test(code))
			.map(([file]) => file)
			.sort();
		expect(own).toEqual(['./DaftarQuery.svelte', './DaftarTables.svelte']);
	});
});
