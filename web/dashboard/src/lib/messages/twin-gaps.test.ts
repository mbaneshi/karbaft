// @ts-nocheck -- reads and writes real files; the dashboard tsconfig has no Node types.
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { englishGaps } from '../../../scripts/vite-locale-twins.mjs';

describe('English files that are incomplete carry their Persian words', () => {
	const root = import.meta.dirname + '/../../..';

	it('is empty when every English file is complete (the recorded baseline today)', () => {
		const gaps = englishGaps(root) ;
		expect(gaps).not.toBeNull();
		expect([...gaps!]).toEqual([]);
	});

	it('names the source files a baseline marks incomplete', () => {
		const dir = mkdtempSync(join(tmpdir(), 'gaps-'));
		mkdirSync(join(dir, 'src/lib/messages'), { recursive: true });
		writeFileSync(join(dir, 'src/lib/messages/english-baseline.json'), JSON.stringify({ 'lib/messages/a.ts': 2, 'lib/messages/b.ts': 0 }));
		expect([...(englishGaps(dir) )]).toEqual(['lib/messages/a.ts']);
	});
});
