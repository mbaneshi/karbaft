import type { Lesson } from './types';

export const PER_LESSON_BYTES = 400 * 1024;
export const TOTAL_BYTES = 2 * 1024 * 1024;

/**
 * What breaks the media budget, in words; empty when it holds. `sizeOf` gives
 * the real size of a file in `media/` by name (undefined when it is missing);
 * `filesOnDisk` lists every file there (`.gitkeep` is ignored).
 */
export function budgetProblems(lessons: Lesson[], sizeOf: (name: string) => number | undefined, filesOnDisk: string[]): string[] {
	const out: string[] = [];
	const files = filesOnDisk.filter((f) => f !== '.gitkeep');
	const used = new Set<string>();
	for (const l of lessons) {
		if (!l.media) continue;
		used.add(l.media.src);
		const size = sizeOf(l.media.src);
		if (size === undefined) {
			out.push(`${l.id}: media file ${l.media.src} is missing`);
			continue;
		}
		if (size !== l.media.bytes) out.push(`${l.id}: bytes is ${l.media.bytes} but ${l.media.src} is ${size}`);
		if (size > PER_LESSON_BYTES) out.push(`${l.id}: ${l.media.src} is over 400 KB (${size})`);
	}
	for (const f of files) if (!used.has(f)) out.push(`${f} in media/ is used by no lesson`);
	const total = files.reduce((s, f) => s + (sizeOf(f) ?? 0), 0);
	if (total > TOTAL_BYTES) out.push(`media totals ${total} bytes, over 2 MB`);
	return out;
}
