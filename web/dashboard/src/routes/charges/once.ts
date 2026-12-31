import { Problem } from '$lib/api';
import { toasts } from '$lib/components';
import { KIT } from '$lib/messages/kit';
import { Earlier, NotKnown, requestId, run } from './logic';

/** Kept in this browser, so a page or a tab opened anew still has it: the id and nothing else. */
const at = (name: string, about: string) => `karb.once:${name}:${about}`;
/** Where the browser keeps nothing: a payment is never stopped by that. */
const here = new Map<string, string>();

function read(key: string): string | undefined {
	try {
		return localStorage.getItem(key) ?? here.get(key);
	} catch {
		return here.get(key);
	}
}
function keep(key: string, id: string) {
	try {
		localStorage.setItem(key, id);
	} catch {
		here.set(key, id);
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

/** The notices that stand, by the money they are about. */
const standing = new Map<string, number>();
/**
 * «This one was not recorded, enter it again», with a name for what it is about.
 * It stands until closed by hand or until that money is recorded: other money
 * says nothing of this one.
 */
export function tellEarlier(e: Earlier, name: string) {
	untell(e.key);
	standing.set(e.key, toasts.show(`${name}: ${KIT.earlier}`, 'info', 0));
}
/** After its write was done it would ask for the same money once more. */
function untell(key: string) {
	const id = standing.get(key);
	if (id !== undefined) toasts.dismiss(id);
	standing.delete(key);
}

const refused = (e: unknown): e is Problem => e instanceof Problem && e.status >= 400 && e.status < 500 && e.status !== 408;

/**
 * Writes money once. The id is made at the first try and stays until that try
 * is settled: "done", or a refusal. "Not known" keeps it, whatever becomes of
 * the window or the page; from then on a refusal settles nothing, for it is
 * about this try and not about the one before. `about` is whose money it is (a
 * lease, a building): another's has an id of its own.
 *
 * The server's "again" means that this time nothing was written, so it is always
 * said (`Earlier`), never taken for "done": the same money can be meant twice.
 * The id is gone by then, and the next try writes.
 *
 * `many`: different ones follow each other under one `about` (a building's
 * expenses), so a notice is about the amount too.
 */
export async function runOnce<T extends { again?: boolean } | undefined>(name: string, about: string, input: Record<string, unknown>, many = false): Promise<T> {
	const key = at(name, about);
	const money = many ? `${key}:${String(input.amount_rial)}` : key;
	const before = read(key);
	const id = before ?? requestId();
	// Before it is sent: the page may be gone before the answer is here.
	if (!before) keep(key, id);
	let got: T;
	try {
		got = await run<T>(name, { ...input, request_id: id });
	} catch (e) {
		if (!refused(e)) throw new NotKnown();
		if (Object.values(e.error_codes ?? {}).includes('reused')) {
			drop(key);
			throw new Earlier(money);
		}
		if (!before) drop(key);
		throw e;
	}
	drop(key);
	if (got?.again) throw new Earlier(money);
	untell(money);
	return got;
}
