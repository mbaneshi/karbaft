/**
 * The reader's own words, in hand before any message file runs. Only the built
 * program imports this: `scripts/vite-own-words.mjs` points each message file
 * here for its twins and packs a language into one file. Nothing a twin imports
 * may import a message file, or the two would wait for each other.
 */
import { WORDS_FOR } from './i18n';
import { showLostWords } from './lostWords';

type Words = Record<string, any>;

/** How long a reader waits on a silent line before the page goes on without them. */
const WAIT_MS = 10_000;

/** The words, or null when the file is refused or does not come: the page then stands without them and says so. */
async function fetched<T>(ask: () => Promise<{ default: T }>): Promise<T | null> {
	let clock: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<null>((done) => (clock = setTimeout(done, WAIT_MS, null)));
	const got = await Promise.race([ask().then((m) => m.default, () => null), late]);
	clearTimeout(clock);
	if (got === null) showLostWords();
	return got;
}

// A Portuguese reader's one file holds both: Portuguese, and the English it lacks.
const both = WORDS_FOR.pt ? await fetched(() => import('virtual:words-pt')) : null;
const english = !WORDS_FOR.pt && WORDS_FOR.en ? await fetched(() => import('virtual:words-en')) : null;

export const EN: Words | null = both ? (both.en as Words) : english;
export const PT: Words | null = both ? (both.pt as Words) : null;
