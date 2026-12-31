import { Problem } from '$lib/api';
import { Earlier, NotKnown, requestId, run } from './logic';

/** Kept in this browser, so a page or a tab opened anew still has it: the id and a mark of what was sent, never the words. */
const at = (name: string, about: string) => `karb.once:${name}:${about}`;
const mark = (text: string) => String([...text].reduce((h, c) => (Math.imul(h, 31) + c.codePointAt(0)!) | 0, 7));

interface Held {
	id: string;
	/** A mark of the first try. A later one may be the one that was written; then `Earlier` only sends the person to look. */
	sent: string;
}
/** Where the browser keeps nothing: a payment is never stopped by that. */
const here = new Map<string, Held>();

function read(key: string): Held | undefined {
	try {
		return JSON.parse(localStorage.getItem(key) ?? 'null') ?? here.get(key);
	} catch {
		return here.get(key);
	}
}
function keep(key: string, held: Held) {
	try {
		localStorage.setItem(key, JSON.stringify(held));
	} catch {
		here.set(key, held);
	}
}
function drop(key: string) {
	here.delete(key);
	try {
		localStorage.removeItem(key);
	} catch {
		// nothing is kept there
	}
}

const refused = (e: unknown): e is Problem => e instanceof Problem && e.status >= 400 && e.status < 500 && e.status !== 408;

/**
 * Writes money once. The id is made at the first try and stays until that try
 * is settled: "done", or a refusal. "Not known" keeps it, whatever becomes of
 * the window or the page; from then on a refusal settles nothing, for it is
 * about this try and not about the one before. `about` is whose money it is (a
 * lease, a building): another's has an id of its own.
 *
 * The server compares an id's subject and amount only. A try that differs in
 * the rest and is answered with "again" was not written either: `Earlier` too.
 */
export async function runOnce<T extends { again?: boolean } | undefined>(name: string, about: string, input: Record<string, unknown>): Promise<T> {
	const key = at(name, about);
	const before = read(key);
	const sent = mark(JSON.stringify(input));
	const id = before?.id ?? requestId();
	// Before it is sent: the page may be gone before the answer is here.
	if (!before) keep(key, { id, sent });
	let got: T;
	try {
		got = await run<T>(name, { ...input, request_id: id });
	} catch (e) {
		if (!refused(e)) throw new NotKnown();
		if (Object.values(e.error_codes ?? {}).includes('reused')) {
			drop(key);
			throw new Earlier();
		}
		if (!before) drop(key);
		throw e;
	}
	drop(key);
	if (got?.again && before && before.sent !== sent) throw new Earlier();
	return got;
}
