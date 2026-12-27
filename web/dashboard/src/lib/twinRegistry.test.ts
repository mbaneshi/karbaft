import { describe, expect, it } from 'vitest';
import { createRegistry } from './twinRegistry';

const chunk = (words: Record<string, unknown>) => async () => ({ default: words as Record<string, Record<string, unknown>> });

describe('the registry of language files', () => {
	it('gives the words of a loaded language', async () => {
		const r = createRegistry('en', { en: chunk({ 'en/a.ts': { X: 1 } }) });
		await r.load(r.chainOf('en'));
		expect(r.twin('en', 'en/a.ts')).toEqual({ X: 1 });
	});

	it('throws when a message file runs before the language the reader needs is loaded', () => {
		const r = createRegistry('en', { en: chunk({}) });
		expect(() => r.twin('en', 'en/a.ts')).toThrow(/before it was loaded/);
	});

	it('is silent for a language nobody asked for', () => {
		const r = createRegistry('fa', { fa: chunk({}), en: chunk({}), pt: chunk({}) });
		expect(r.twin('en', 'en/a.ts')).toEqual({});
		expect(r.twin('pt', 'pt/a.ts')).toEqual({});
		const en = createRegistry('en', { en: chunk({}), pt: chunk({}) });
		expect(en.twin('pt', 'pt/a.ts')).toEqual({});
	});

	it('refuses a file of the reader\'s own language that the chunk does not hold', async () => {
		const r = createRegistry('pt', { pt: chunk({ 'pt/a.ts': {} }) });
		await r.load(['pt']);
		expect(() => r.twin('pt', 'pt/b.ts')).toThrow(/missing twin/);
	});

	it('a reader of Portuguese gets an English file only where the chunk holds one', async () => {
		const r = createRegistry('pt', { pt: chunk({ 'pt/a.ts': { P: 1 }, 'en/charges.ts': { E: 2 } }) });
		await r.load(r.chainOf('pt'));
		expect(r.chainOf('pt')).toEqual(['pt']);
		expect(r.twin('en', 'en/charges.ts')).toEqual({ E: 2 });
		expect(r.twin('en', 'en/a.ts')).toEqual({}); // Portuguese is complete there: no English needed
	});

	it('treats every language as a chunk, Persian too', () => {
		const r = createRegistry('fa', { fa: chunk({}), en: chunk({}) });
		expect(r.chainOf('fa')).toEqual(['fa']);
		expect(r.chainOf('xx')).toEqual([]);
	});

	it('gives Persian only to a reader of Persian: undefined for the others, a throw when it is late', async () => {
		const en = createRegistry('en', { fa: chunk({ 'a.ts#0': { x: 1 } }), en: chunk({}) });
		expect(en.fa('a.ts#0')).toBeUndefined();
		const fa = createRegistry('fa', { fa: chunk({ 'a.ts#0': { x: 1 } }) });
		expect(() => fa.fa('a.ts#0')).toThrow(/before it was loaded/);
		await fa.load(['fa']);
		expect(fa.fa('a.ts#0')).toEqual({ x: 1 });
		expect(() => fa.fa('b.ts#0')).toThrow(/missing Persian/);
	});
});
