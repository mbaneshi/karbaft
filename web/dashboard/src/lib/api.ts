import type { Errors, Group } from './types';

/** A non-2xx API response, parsed from application/problem+json. */
export class Problem extends Error {
	status: number;
	title: string;
	detail: string;
	errors?: Errors;
	current_version?: number;

	constructor(init: {
		status: number;
		title: string;
		detail: string;
		errors?: Errors;
		current_version?: number;
	}) {
		super(init.detail || init.title);
		this.name = 'Problem';
		this.status = init.status;
		this.title = init.title;
		this.detail = init.detail;
		this.errors = init.errors;
		this.current_version = init.current_version;
	}
}

async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
	const res = await fetch(path, {
		method,
		credentials: 'same-origin',
		headers: body === undefined ? undefined : { 'content-type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	if (!res.ok) {
		let p: Partial<Problem> = {};
		try {
			p = await res.json();
		} catch {
			// non-JSON error body: fall through to the status text
		}
		throw new Problem({
			status: res.status,
			title: p.title ?? res.statusText,
			detail: p.detail ?? res.statusText,
			errors: p.errors,
			current_version: p.current_version
		});
	}
	if (res.status === 204) return undefined as T;
	return (await res.json()) as T;
}

export interface Me {
	sub: string;
	username: string;
	perms: string[];
}

export const login = (username: string, password: string) =>
	request<void>('POST', '/v1/auth/login', { username, password });
export const logout = () => request<void>('POST', '/v1/auth/logout');
export const me = () => request<Me>('GET', '/v1/me');
export const schema = () => request<{ groups: Group[] }>('GET', '/v1/schema');
export const getSettings = (group: string) =>
	request<{ value: Record<string, unknown>; version: number }>(
		'GET',
		`/v1/settings/${encodeURIComponent(group)}`
	);
export const putSettings = (group: string, value: Record<string, unknown>, version: number) =>
	request<{ version: number }>('PUT', `/v1/settings/${encodeURIComponent(group)}`, {
		value,
		version
	});
