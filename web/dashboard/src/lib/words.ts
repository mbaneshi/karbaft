/**
 * The reader's own words, in hand before any message file runs. Only the built
 * program imports this: `scripts/vite-own-words.mjs` points each message file
 * here for its twins and packs a language into one file. Nothing a twin imports
 * may import a message file, or the two would wait for each other.
 */
import { WORDS_FOR } from './i18n';

type Words = Record<string, any>;

// Both asked for at once: one after the other costs a Portuguese reader a round trip.
const [en, pt] = await Promise.all([
	WORDS_FOR.en ? import('virtual:words-en') : null,
	WORDS_FOR.pt ? import('virtual:words-pt') : null
]);

export const EN: Words | null = en?.default ?? null;
export const PT: Words | null = pt?.default ?? null;
