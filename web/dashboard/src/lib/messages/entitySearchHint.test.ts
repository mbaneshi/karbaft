/**
 * The generic list (`/e/[type]`) searches the title of each record and
 * nothing else: the kernel's list query matches `search_key`, which is made
 * from the record type's title field alone (`crates/core/src/entity/mod.rs`).
 * The hint under the search box must not promise more, in any language.
 */
import { describe, expect, it } from 'vitest';

const FILES = import.meta.glob(['/src/lib/messages/entities.ts', '/src/lib/messages/*/entities.ts'], { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;

function hint(file: string): string {
	const m = /^\tsearchHint:\s*(['"`])(.*)\1,?$/m.exec(file);
	if (!m) throw new Error('no searchHint line');
	return m[2];
}

describe('the hint under the generic list search', () => {
	const hints = Object.entries(FILES).map(([path, file]) => [path, hint(file)] as const);

	it('is read in Persian, English and Portuguese', () => {
		expect(hints.map(([path]) => path).sort()).toEqual(['/src/lib/messages/en/entities.ts', '/src/lib/messages/entities.ts', '/src/lib/messages/pt/entities.ts']);
	});

	it.each(hints)('%s does not promise a search of all the text', (_path, text) => {
		expect(text).not.toMatch(/همهٔ متن|all text|todo o texto/i);
	});

	it.each(hints)('%s says the search is by name or title', (_path, text) => {
		expect(text).toMatch(/نام یا عنوان|name or title|nome ou título/i);
	});
});
