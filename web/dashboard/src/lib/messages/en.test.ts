import { describe, expect, it } from 'vitest';
import { LESSONS } from '$lib/lessons';
import * as EN_LESSONS from './en/lessons';

const twins = import.meta.glob<string>('./en/*.ts', { query: '?raw', import: 'default', eager: true });
// A twin's Persian file is a message file here, a route's `messages.ts`, `wallet.ts` or a lesson file.
const sources = import.meta.glob<string>(['./*.ts', '!./*.test.ts', '../../routes/**/messages.ts', '../wallet.ts', '../lessons/*.ts', '!../lessons/*.test.ts'], {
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
			const importers = Object.values(sources).filter((t) => new RegExp(`from '(\\./|\\$lib/messages/|\\./messages/|\\.\\./messages/)en/${base}'`).test(t));
			expect(importers.length).toBeGreaterThan(0);
		});
	}
});

describe('English lessons keep the Persian lessons\' shape', () => {
	for (const l of LESSONS) {
		it(`${l.id}: same number of steps, yours, ours and words`, () => {
			const en = (EN_LESSONS as unknown as Record<string, typeof l>)[l.id];
			expect(en.steps).toHaveLength(l.steps.length);
			expect(en.yours).toHaveLength(l.yours.length);
			expect(en.ours).toHaveLength(l.ours.length);
			expect(en.words).toHaveLength(l.words.length);
			expect(Boolean(en.screen)).toBe(Boolean(l.screen));
		});
	}
});
