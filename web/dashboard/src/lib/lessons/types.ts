/** A plain-language lesson for the site's owner (#202). The shape is fixed by the owner-lessons spec. */
export type LessonId = 'website' | 'domain' | 'payment' | 'sms' | 'ai' | 'ladder' | 'bands' | 'blocks' | 'history' | 'moduleBlocks' | 'price' | 'hours' | 'photo' | 'closeDay' | 'rent';

export interface LessonMedia {
	/** A bare file name (e.g. `domain.webp`) of a file under `src/lib/lessons/media/`. */
	src: string;
	kind: 'image' | 'video';
	/** The text alternative; required, never empty. */
	alt: string;
	/** The file's size, written by hand; the budget test checks it against the file on disk. */
	bytes: number;
}

export interface Lesson {
	id: LessonId;
	/** A record type of the module the lesson is about: listed only where it is on. */
	needs?: string;
	/** The question. */
	title: string;
	/** A two-or-three-word label for links, e.g. «دامنه». */
	short: string;
	/** One sentence. */
	answer: string;
	/** The everyday comparison. */
	comparison: string;
	/** 3 to 5 steps. */
	steps: string[];
	/** What the owner does. */
	yours: string[];
	/** What we do. */
	ours: string[];
	/** 2 to 4 words, each with one plain line. */
	words: { term: string; meaning: string }[];
	media?: LessonMedia;
	/** A dashboard path without the base. */
	screen?: { href: string; label: string };
}

/** Wraps a Latin run (a domain, `.ir`) in Unicode isolates (LRI ... PDI) so it keeps its order inside Persian text. */
export const ltr = (s: string): string => `\u2066${s}\u2069`;

const ISOLATED = /\u2066[^\u2069]*\u2069/g;

/** Every text a lesson shows. */
function texts(l: Lesson): string[] {
	return [l.title, l.short, l.answer, l.comparison, ...l.steps, ...l.yours, ...l.ours, ...l.words.flatMap((w) => [w.term, w.meaning]), ...(l.media ? [l.media.alt] : []), ...(l.screen ? [l.screen.label] : [])];
}

/** What is wrong with a lesson, in words; empty when it keeps the spec's shape. */
export function lessonProblems(l: Lesson): string[] {
	const out: string[] = [];
	for (const k of ['title', 'short', 'answer', 'comparison'] as const) if (l[k].trim() === '') out.push(`${k} is empty`);
	if (l.steps.length < 3 || l.steps.length > 5) out.push(`steps must be 3 to 5, got ${l.steps.length}`);
	if (l.yours.length === 0) out.push('yours is empty');
	if (l.ours.length === 0) out.push('ours is empty');
	if (l.words.length < 2 || l.words.length > 4) out.push(`words must be 2 to 4, got ${l.words.length}`);
	for (const w of l.words) if (w.term.trim() === '' || w.meaning.trim() === '') out.push('a word has no term or meaning');
	if (l.media && l.media.alt.trim() === '') out.push('media has no alt text');
	if (l.screen && (l.screen.href.trim() === '' || l.screen.label.trim() === '')) out.push('screen has no href or label');
	for (const t of texts(l)) if (/[A-Za-z0-9]/.test(t.replace(ISOLATED, ''))) out.push(`a Latin run is not isolated (LRI to PDI): ${t}`);
	return out;
}
