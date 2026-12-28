import { describe, expect, it } from 'vitest';
import { budgetProblems } from './budget';
import { LESSONS, lessonById } from './index';
import { lessonProblems, ltr, type Lesson } from './types';

type Fs = {
	existsSync(p: string): boolean;
	statSync(p: string): { size: number };
	readdirSync(p: string): string[];
};
const proc = (globalThis as unknown as { process?: { getBuiltinModule?: (id: string) => unknown } }).process;
if (!proc?.getBuiltinModule) throw new Error('lessons.test.ts needs Node 22+ (process.getBuiltinModule) to read lesson media from disk');
// The project has no Node types (editor-only tsconfig); the test runs in Node, so reach `fs` through the runtime.
const fs = proc.getBuiltinModule('node:fs') as Fs;
const { fileURLToPath } = proc.getBuiltinModule('node:url') as { fileURLToPath(u: URL): string };
const mediaUrl = new URL('./media/', import.meta.url);
// Vitest may hand over a plain `/src/...` module id instead of a file: URL.
const MEDIA_DIR = mediaUrl.protocol === 'file:' ? fileURLToPath(mediaUrl) : (proc as unknown as { cwd(): string }).cwd() + mediaUrl.pathname;

const KB = 1024;
const base = LESSONS.find((l) => l.id === 'website')!;
const withMedia = (id: Lesson['id'], src: string, bytes: number): Lesson => ({ ...base, id, media: { src, kind: 'image', alt: 'x', bytes } });

describe('lessons', () => {
	it('every lesson has the shape the spec fixes', () => {
		for (const l of LESSONS) expect(lessonProblems(l), l.id).toEqual([]);
		const ids = LESSONS.map((l) => l.id);
		expect(ids).toEqual(['price', 'hours', 'photo', 'closeDay', 'website', 'domain', 'payment', 'sms', 'ai', 'ladder', 'bands', 'blocks', 'history', 'moduleBlocks', 'rent']);
		expect(lessonById('website')?.title).toBe('سایت چطور کار می‌کند؟');
		expect(lessonById('nope')).toBeUndefined();
	});

	it('the shape check rejects a broken lesson', () => {
		const word = { term: 'الف', meaning: 'ب' };
		expect(lessonProblems({ ...base, steps: ['یک', 'دو'] })).not.toEqual([]);
		expect(lessonProblems({ ...base, words: Array.from({ length: 6 }, () => word) })).not.toEqual([]);
		expect(lessonProblems({ ...base, media: { src: 'x.png', kind: 'image', alt: ' ', bytes: 1 } })).not.toEqual([]);
	});

	it('a Latin run must be isolated (LRI to PDI)', () => {
		const bare = lessonProblems({ ...base, answer: 'سایت example.ir شما' });
		expect(bare.join()).toMatch(/Latin run/);
		expect(lessonProblems({ ...base, answer: `سایت ${ltr('example.ir')} شما` })).toEqual([]);
		expect(lessonProblems({ ...base, words: [{ term: '.ir', meaning: 'ب' }, ...base.words.slice(1)] }).join()).toMatch(/Latin run/);
		expect(lessonProblems({ ...base, words: [{ term: ltr('.ir'), meaning: 'ب' }, ...base.words.slice(1)] })).toEqual([]);
	});

	it('media stays within the budget (the real files)', () => {
		const files = fs.readdirSync(MEDIA_DIR);
		const sizeOf = (n: string) => (fs.existsSync(MEDIA_DIR + n) ? fs.statSync(MEDIA_DIR + n).size : undefined);
		expect(budgetProblems(LESSONS, sizeOf, files)).toEqual([]);
	});
});

describe('the budget check', () => {
	const sizes: Record<string, number> = {};
	const run = (lessons: Lesson[], disk: string[] = Object.keys(sizes)) => budgetProblems(lessons, (n) => sizes[n], disk);

	it('passes a small, referenced, correctly sized file', () => {
		sizes['a.webp'] = 100 * KB;
		expect(run([withMedia('domain', 'a.webp', 100 * KB)])).toEqual([]);
		delete sizes['a.webp'];
	});

	it('flags a lesson over 400 KB', () => {
		sizes['big.mp4'] = 500 * KB;
		expect(run([withMedia('domain', 'big.mp4', 500 * KB)]).join()).toMatch(/over 400 KB/);
		delete sizes['big.mp4'];
	});

	it('flags a total over 2 MB, counting every file on disk', () => {
		const names = ['1', '2', '3', '4', '5', '6'].map((n) => `${n}.webp`);
		for (const n of names) sizes[n] = 350 * KB; // 2.1 MB in all
		const ls = names.map((n, i) => withMedia((['domain', 'payment', 'sms', 'ai', 'website', 'domain'] as const)[i], n, 350 * KB));
		expect(run(ls).join()).toMatch(/over 2 MB/);
		for (const n of names) delete sizes[n];
	});

	it('flags a file no lesson uses, but not .gitkeep', () => {
		sizes['orphan.mp4'] = 10 * KB;
		expect(run([base], ['orphan.mp4', '.gitkeep']).join()).toMatch(/orphan\.mp4 in media\/ is used by no lesson/);
		expect(run([base], ['.gitkeep'])).toEqual([]);
		delete sizes['orphan.mp4'];
	});

	it('flags a missing file', () => {
		expect(run([withMedia('domain', 'gone.webp', 5)], []).join()).toMatch(/gone\.webp is missing/);
	});

	it('flags a wrong bytes value', () => {
		sizes['b.webp'] = 100 * KB;
		expect(run([withMedia('domain', 'b.webp', 99 * KB)]).join()).toMatch(/bytes is 101376 but b\.webp is 102400/);
		delete sizes['b.webp'];
	});
});
