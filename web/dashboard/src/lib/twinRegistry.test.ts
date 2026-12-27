import { describe, expect, it } from 'vitest';
import { createRegistry } from './twinRegistry';

const chunk = (words: Record<string, Record<string, unknown>>) => async () => ({ default: words });

describe('the registry of language files', () => {
	it('gives the words of a loaded language', async () => {
		const r = createRegistry('en', { en: chunk({ 'a.ts': { X: 1 } }) });
		await r.load(r.chainOf('en'));
		expect(r.twin('en', 'a.ts')).toEqual({ X: 1 });
	});

	it('throws when a message file runs before the language the reader needs is loaded', () => {
		const r = createRegistry('en', { en: chunk({}) });
		expect(() => r.twin('en', 'a.ts')).toThrow(/before it was loaded/);
	});

	it('is silent for a language nobody asked for', () => {
		const r = createRegistry('fa', { en: chunk({}), pt: chunk({}) });
		expect(r.twin('en', 'a.ts')).toEqual({});
		expect(r.twin('pt', 'a.ts')).toEqual({});
		const en = createRegistry('en', { en: chunk({}), pt: chunk({}) });
		expect(en.twin('pt', 'a.ts')).toEqual({});
	});

	it('refuses a file the loaded chunk does not hold', async () => {
		const r = createRegistry('pt', { pt: chunk({ 'a.ts': {} }) });
		await r.load(['pt']);
		expect(() => r.twin('pt', 'b.ts')).toThrow(/missing twin/);
	});

	it('needs no chunk for Persian', () => {
		const r = createRegistry('fa', { en: chunk({}) });
		expect(r.chainOf('fa')).toEqual([]);
		expect(r.chainOf('en')).toEqual(['en']);
	});
});
