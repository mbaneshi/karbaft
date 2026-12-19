import { describe, expect, it } from 'vitest';

const twins = import.meta.glob<string>('./en/*.ts', { query: '?raw', import: 'default', eager: true });
const sources = import.meta.glob<string>(['./*.ts', '!./*.test.ts'], {
	query: '?raw',
	import: 'default',
	eager: true
});

describe('English message twins', () => {
	for (const [path, text] of Object.entries(twins)) {
		const base = path.replace('./en/', '').replace(/\.ts$/, '');
		it(`${base}: no Persian or Arabic script`, () => {
			expect(text.match(/[؀-ۿ]/g) ?? []).toEqual([]);
		});
		it(`${base}: the Persian file imports its twin`, () => {
			expect(sources[`./${base}.ts`]).toContain(`from './en/${base}'`);
		});
	}
});
