import { describe, expect, it } from 'vitest';
import { LESSONS, lessonById } from './index';
import { lessonProblems, type Lesson } from './types';

// The project has no Node types (Bun-style tsconfig, editor-only); the test runs in Node, so reach `fs` through the runtime.
const fs = (globalThis as unknown as { process: { getBuiltinModule(id: 'node:fs'): { existsSync(p: string): boolean; statSync(p: string): { size: number } } } }).process.getBuiltinModule('node:fs');
const MEDIA_DIR = new URL('./media/', import.meta.url).pathname;
const PER_LESSON = 400 * 1024;
const TOTAL = 2 * 1024 * 1024;

describe('lessons', () => {
	it('every lesson has the shape the spec fixes', () => {
		for (const l of LESSONS) expect(lessonProblems(l), l.id).toEqual([]);
		const ids = LESSONS.map((l) => l.id);
		expect(new Set(ids).size).toBe(ids.length);
		expect(lessonById('website')?.title).toBe('سایت چطور کار می‌کند؟');
		expect(lessonById('nope')).toBeUndefined();
	});

	it('the shape check rejects a broken lesson', () => {
		const ok = LESSONS[0];
		const word = { term: 'الف', meaning: 'ب' };
		const twoSteps: Lesson = { ...ok, steps: ['یک', 'دو'] };
		const sixWords: Lesson = { ...ok, words: Array.from({ length: 6 }, () => word) };
		const noAlt: Lesson = { ...ok, media: { src: 'x.png', kind: 'image', alt: ' ', bytes: 1 } };
		expect(lessonProblems(twoSteps)).not.toEqual([]);
		expect(lessonProblems(sixWords)).not.toEqual([]);
		expect(lessonProblems(noAlt)).not.toEqual([]);
	});

	it('media stays within the budget', () => {
		let sum = 0;
		for (const l of LESSONS) {
			if (!l.media) continue;
			const file = MEDIA_DIR + (l.media.src.split('/').pop() ?? '');
			expect(fs.existsSync(file), `${l.id}: ${file}`).toBe(true);
			const size = fs.statSync(file).size;
			expect(size, `${l.id} bytes`).toBe(l.media.bytes);
			expect(size, l.id).toBeLessThanOrEqual(PER_LESSON);
			sum += size;
		}
		expect(sum).toBeLessThanOrEqual(TOTAL);
	});
});
