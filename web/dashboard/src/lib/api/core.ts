import { LATIN, bilingual } from '$lib/i18n';
import { named } from '$lib/serverNames';
import type { Errors } from '$lib/types';

/** A non-2xx API response, parsed from application/problem+json. */
/** What the server says it would do before a command that reaches outside, pays or erases. */
export interface Asked {
	preview: { before?: Record<string, unknown> | null; after?: Record<string, unknown> | null };
	confirm: string;
}

export class Problem extends Error {
	status: number;
	title: string;
	detail: string;
	code?: string;
	errors?: Errors;
	error_codes?: Errors;
	current_version?: number;
	/** The door's question (`command.confirmation_needed`): what would happen, and what to send back. */
	asked?: Asked;
	/** One-time codes (#192): tries left. */
	left?: number;
	/** A stopped assistant turn that had started, and what the wallet took for it. */
	unfinished?: boolean;
	charged_rial?: number;

	constructor(init: {
		status: number;
		title: string;
		detail: string;
		code?: string;
		errors?: Errors;
		error_codes?: Errors;
		current_version?: number;
		asked?: Asked;
		left?: number;
		unfinished?: boolean;
		charged_rial?: number;
	}) {
		super(init.detail || init.title);
		this.name = 'Problem';
		this.status = init.status;
		this.title = init.title;
		this.detail = init.detail;
		this.code = init.code;
		this.errors = init.errors;
		this.error_codes = init.error_codes;
		this.current_version = init.current_version;
		this.asked = init.asked;
		this.left = init.left;
		this.unfinished = init.unfinished;
		this.charged_rial = init.charged_rial;
	}
}

/**
 * The server said no, so nothing was done. Anything else that is not an answer
 * (a server error, a lost line, a 408) leaves it not known.
 */
export const isRefusal = (e: unknown): e is Problem => e instanceof Problem && e.status >= 400 && e.status < 500 && e.status !== 408;

/**
 * How many writes have been made (started or finished) since the page opened. A POST, PUT, PATCH or
 * DELETE counts, unless its caller says it only reads (`read`: a command that is a question).
 * An answer kept from before a write may be out of date; one kept from after the last write is not.
 */
let writes = 0;
export const writeCount = () => writes;

/** Answers kept until the next write, by name (`keepUntilWrite`). */
const kept = new Map<string, { at: number; since: number; answer: Promise<unknown> }>();

/**
 * How long a kept answer may be used, at the most. THIS page knows only its own writes. The
 * assistant, a second tab, a colleague, or the control room can switch a module on, change the
 * site's name or its settings schema without this page seeing it, so a kept answer is also dropped
 * when the tab becomes visible again, and never older than this.
 */
const KEPT_FOR_MS = 60_000;
if (typeof document !== 'undefined') {
	document.addEventListener('visibilitychange', () => {
		if (document.visibilityState === 'visible') kept.clear();
	});
}

/**
 * An answer that does not change unless something is written (the site's modules, its name, the
 * schema of its settings): asked for ONCE and handed to every part that needs it, each with a copy
 * of its own, until the next write. A write is any POST, PUT, PATCH or DELETE that is not marked as
 * only a read, so a module switched on or off, a sign-in and a saved setting all make the next
 * ask go to the server. A failed ask is not kept. Reads that CHANGE on their own (counts, lists
 * that others edit) must not use this: they are asked each time. Everybody gets a copy, the first
 * asker too, so one part changing its object changes nobody else's.
 */
export async function keepUntilWrite<T>(name: string, load: () => Promise<T>): Promise<T> {
	const held = kept.get(name);
	if (held && held.at === writes && Date.now() - held.since < KEPT_FOR_MS) return structuredClone(await held.answer) as T;
	const mine = { at: writes, since: Date.now(), answer: load() as Promise<unknown> };
	kept.set(name, mine);
	mine.answer.catch(() => {
		if (kept.get(name) === mine) kept.delete(name);
	});
	return structuredClone(await mine.answer) as T;
}

/** Drop a kept answer (a part that needs a fresh one on purpose, or a test). */
export const forgetKept = (name: string) => void kept.delete(name);

/**
 * GETs under way, by address, with the write count they began at: a second ask for the same address
 * rides on the first ONLY if no write has happened since the first began (an ask made after a write
 * must see the write, so it asks anew).
 */
const underway = new Map<string, { at: number; answer: Promise<unknown> }>();

/** What a call may say about itself. */
export interface CallOptions {
	/** A POST that only reads (a command that answers a question): it is not a write. */
	read?: boolean;
	/** The person's yes to what the door showed: the `confirm` of its question. */
	confirm?: string;
}

/**
 * One API call: JSON in, JSON out, a `Problem` on any non-2xx. EVERY call of the dashboard goes
 * through here, so this is where a question asked twice at once is asked once: while a GET for an
 * address is under way (no abort signal on it) and no write has happened since it began, another
 * GET for the same address gets that answer, and no second request leaves. EVERY asker gets a copy
 * of its own. A part that needs a fresh answer on purpose asks after the first has come back.
 */
export function request<T>(method: string, path: string, body?: unknown, signal?: AbortSignal, options?: CallOptions): Promise<T> {
	const write = method !== 'GET' && !options?.read;
	if (write) writes++;
	if (method === 'GET' && body === undefined && !signal) {
		const running = underway.get(path);
		if (running && running.at === writes) return (running.answer as Promise<T>).then((v) => structuredClone(v));
		const mine = { at: writes, answer: send<T>(method, path, body, signal) as Promise<unknown> };
		underway.set(path, mine);
		const done = () => {
			if (underway.get(path) === mine) underway.delete(path);
		};
		mine.answer.then(done, done);
		return (mine.answer as Promise<T>).then((v) => structuredClone(v));
	}
	const call = send<T>(method, path, body, signal, options?.confirm);
	if (!write) return call;
	const after = () => void writes++;
	call.then(after, after);
	return call;
}

async function send<T>(method: string, path: string, body?: unknown, signal?: AbortSignal, confirm?: string): Promise<T> {
	const sent: Record<string, string> = {};
	if (body !== undefined) sent['content-type'] = 'application/json';
	if (confirm) sent['x-karb-confirm'] = confirm;
	const res = await fetch(path, {
		method,
		signal,
		credentials: 'same-origin',
		headers: body === undefined ? undefined : sent,
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	if (!res.ok) {
		let p: Record<string, unknown> = {};
		try {
			const parsed: unknown = await res.json();
			if (parsed !== null && typeof parsed === 'object') p = parsed as Record<string, unknown>;
		} catch {
			// non-JSON error body (e.g. a proxy's HTML page): use the generic message
		}
		const text = (v: unknown) => (typeof v === 'string' && v !== '' ? v : undefined);
		const generic = `خطای سرور (${res.status})`;
		throw new Problem({
			status: res.status,
			title: text(p.title) ?? generic,
			detail: text(p.detail) ?? generic,
			code: text(p.code),
			errors:
				p.errors !== null && typeof p.errors === 'object' ? (p.errors as Errors) : undefined,
			error_codes:
				p.error_codes !== null && typeof p.error_codes === 'object'
					? (p.error_codes as Errors)
					: undefined,
			current_version: typeof p.current_version === 'number' ? p.current_version : undefined,
			asked: typeof p.confirm === 'string' ? { confirm: p.confirm, preview: (p.preview ?? {}) as Asked['preview'] } : undefined,
			left: typeof p.left === 'number' ? p.left : undefined,
			unfinished: p.unfinished === true || undefined,
			charged_rial: typeof p.charged_rial === 'number' ? p.charged_rial : undefined
		});
	}
	if (res.status === 204) return undefined as T;
	const data = (await res.json()) as T;
	// Definitions arrive with Persian names; an English dashboard says them in English.
	return LATIN && method === 'GET' ? named(path, data, () => keepUntilWrite('site/info', () => request('GET', '/v1/site/info'))) : data;
}

/** Shown when fetch itself fails (offline, server restarting). */
export const NETWORK_ERROR = bilingual<string>(
	'اتصال به سرور برقرار نشد.',
	'The server could not be reached.',
	'Não foi possível contactar o servidor.'
);
