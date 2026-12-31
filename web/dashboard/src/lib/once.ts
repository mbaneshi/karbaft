import { Problem } from '$lib/api';
import { toasts } from '$lib/components';
import { KIT } from '$lib/messages/kit';

/**
 * A write that is made once, whatever the line does: money, a booking. The
 * server keeps one row for one id; here the id is kept until the try is settled.
 */

/** The line broke or the server gave no answer: it may be written, or not. */
export class NotKnown extends Error {}
/** An earlier try under this id had been written, and this one was not. */
export class Earlier extends Error {
	/** `key`: what it is about, for its notice. */
	constructor(readonly key: string) {
		super();
	}
}

/** An id the server takes once; works on a plain-http box too. */
export function requestId(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(16));
	return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

/** Kept in this browser, so a page or a tab opened anew still has it: the id, and when it was made where it is let go after a while. */
const at = (name: string, about: string) => `karb.once:${name}:${about}`;
/** Where the browser keeps nothing: a write is never stopped by that. */
const here = new Map<string, string>();

function held(key: string): string | undefined {
	try {
		return localStorage.getItem(key) ?? here.get(key);
	} catch {
		return here.get(key);
	}
}
function read(key: string, letGoAfter?: number): string | undefined {
	const [id, made] = held(key)?.split('@') ?? [];
	return letGoAfter !== undefined && Date.now() - Number(made ?? 0) > letGoAfter ? undefined : id;
}
function keep(key: string, id: string, letGoAfter?: number) {
	const text = letGoAfter === undefined ? id : `${id}@${Date.now()}`;
	try {
		localStorage.setItem(key, text);
	} catch {
		here.set(key, text);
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

/** The notices that stand, by what they are about. */
const standing = new Map<string, number>();
/**
 * «This one was not recorded, enter it again», with a name for what it is about.
 * It stands until closed by hand or until that is written: another's says
 * nothing of this one.
 */
export function tellEarlier(e: Earlier, name: string) {
	untell(e.key);
	standing.set(e.key, toasts.show(`${name}: ${KIT.earlier}`, 'info', 0));
}
/** After its write was done it would ask for the same once more. */
function untell(key: string) {
	const id = standing.get(key);
	if (id !== undefined) toasts.dismiss(id);
	standing.delete(key);
}

const refused = (e: unknown): e is Problem => e instanceof Problem && e.status >= 400 && e.status < 500 && e.status !== 408;

export interface Rule<T> {
	/** The server's code for «this id wrote something else», or how it says it. */
	conflict: string | ((e: Problem) => boolean);
	/**
	 * Whether the answer is about this try, not an earlier one under the same id.
	 * `retried`: an earlier try was not settled, so it may be. If this cannot be
	 * found out, it throws, and nothing is settled.
	 */
	mine: (got: T, retried: boolean) => boolean | Promise<boolean>;
	/**
	 * How long an unsettled try is remembered, in milliseconds. Only for what is
	 * meant again later in the same words, as a notice is; never for money.
	 */
	letGoAfter?: number;
	/** What a notice is about, where different ones follow each other under one `about`. */
	of?: string;
}

/**
 * Writes once. The id is made at the first try and stays until that try is
 * settled: "done", or a refusal. "Not known" keeps it, whatever becomes of the
 * window or the page; from then on a refusal settles nothing, for it is about
 * this try and not about the one before. `about` is whose it is (a lease, a
 * building, a booking): another's has an id of its own. It stands in the
 * browser, so it is never a person's name or number.
 */
export async function once<T>(name: string, about: string, send: (id: string) => Promise<T>, rule: Rule<T>): Promise<T> {
	const key = at(name, about);
	const notice = rule.of === undefined ? key : `${key}:${rule.of}`;
	const before = read(key, rule.letGoAfter);
	const id = before ?? requestId();
	// Before it is sent: the page may be gone before the answer is here.
	if (!before) keep(key, id, rule.letGoAfter);
	let got: T;
	try {
		got = await send(id);
	} catch (e) {
		if (!refused(e)) throw new NotKnown();
		const { conflict } = rule;
		if (typeof conflict === 'string' ? e.code === conflict || Object.values(e.error_codes ?? {}).includes(conflict) : conflict(e)) {
			drop(key);
			throw new Earlier(notice);
		}
		if (!before) drop(key);
		throw e;
	}
	let mine: boolean;
	try {
		mine = await rule.mine(got, !!before);
	} catch {
		throw new NotKnown();
	}
	drop(key);
	if (!mine) throw new Earlier(notice);
	untell(notice);
	return got;
}
