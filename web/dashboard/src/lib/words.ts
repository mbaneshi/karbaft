/**
 * The reader's own words, in hand before any message file runs. Only the built
 * program imports this: `scripts/vite-own-words.mjs` points each message file
 * here for its twins and packs a language into one file. Nothing a twin imports
 * may import a message file, or the two would wait for each other.
 */
import { WORDS_FOR } from './i18n';

type Words = Record<string, any>;

// A Portuguese reader's one file holds both: Portuguese, and the English it lacks.
const both = WORDS_FOR.pt ? (await import('virtual:words-pt')).default : null;
const english = !both && WORDS_FOR.en ? (await import('virtual:words-en')).default : null;

export const EN: Words | null = both ? (both.en as Words) : english;
export const PT: Words | null = both ? (both.pt as Words) : null;
