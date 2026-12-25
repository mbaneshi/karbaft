import { LOCALE } from '$lib/i18n';
import { named } from '$lib/serverNames';
import type { Errors } from '$lib/types';

/** A non-2xx API response, parsed from application/problem+json. */
export class Problem extends Error {
	status: number;
	title: string;
	detail: string;
	code?: string;
	errors?: Errors;
	error_codes?: Errors;
	current_version?: number;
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
		this.left = init.left;
		this.unfinished = init.unfinished;
		this.charged_rial = init.charged_rial;
	}
}

/** One API call: JSON in, JSON out, a `Problem` on any non-2xx. */
export async function request<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
	const res = await fetch(path, {
		method,
		signal,
		credentials: 'same-origin',
		headers: body === undefined ? undefined : { 'content-type': 'application/json' },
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
			left: typeof p.left === 'number' ? p.left : undefined,
			unfinished: p.unfinished === true || undefined,
			charged_rial: typeof p.charged_rial === 'number' ? p.charged_rial : undefined
		});
	}
	if (res.status === 204) return undefined as T;
	const data = (await res.json()) as T;
	// Definitions arrive with Persian names; an English dashboard says them in English.
	return LOCALE === 'en' && method === 'GET' ? named(path, data, () => request('GET', '/v1/site/info')) : data;
}

/** Shown when fetch itself fails (offline, server restarting). */
export const NETWORK_ERROR = 'اتصال به سرور برقرار نشد.';
