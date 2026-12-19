import { describe, expect, it } from 'vitest';

const twins = import.meta.glob<string>('./en/*.ts', { query: '?raw', import: 'default', eager: true });
// A twin's Persian file is a message file here, a route's `messages.ts`, or `wallet.ts`.
const sources = import.meta.glob<string>(['./*.ts', '!./*.test.ts', '../../routes/**/messages.ts', '../wallet.ts'], {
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
			const importers = Object.values(sources).filter((t) => new RegExp(`from '(\\./|\\$lib/messages/|\\./messages/)en/${base}'`).test(t));
			expect(importers.length).toBeGreaterThan(0);
		});
	}
});
