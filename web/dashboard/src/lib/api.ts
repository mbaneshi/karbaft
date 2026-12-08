import type {
	ChatReply,
	ChangesetView,
	ChatMessage,
	EntityRow,
	Revision,
	Errors,
	Group,
	LedgerEntry,
	ModuleInfo,
	WalletStatus
} from './types';

/** A non-2xx API response, parsed from application/problem+json. */
export class Problem extends Error {
	status: number;
	title: string;
	detail: string;
	code?: string;
	errors?: Errors;
	error_codes?: Errors;
	current_version?: number;

	constructor(init: {
		status: number;
		title: string;
		detail: string;
		code?: string;
		errors?: Errors;
		error_codes?: Errors;
		current_version?: number;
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
			current_version: typeof p.current_version === 'number' ? p.current_version : undefined
		});
	}
	if (res.status === 204) return undefined as T;
	return (await res.json()) as T;
}

/** Shown when fetch itself fails (offline, server restarting). */
export const NETWORK_ERROR = 'اتصال به سرور برقرار نشد.';

export interface Me {
	sub: string;
	username: string;
	perms: string[];
}

export const login = (username: string, password: string) =>
	request<void>('POST', '/v1/auth/login', { username, password });
export const logout = () => request<void>('POST', '/v1/auth/logout');
export const me = () => request<Me>('GET', '/v1/auth/me');
export const changePassword = (current: string, next: string) =>
	request<void>('POST', '/v1/auth/password', { current, new: next });
export const revokeSessions = () =>
	request<{ revoked: number }>('POST', '/v1/auth/sessions/revoke');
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

export const modules = () => request<ModuleInfo[]>('GET', '/v1/modules');

const ent = (type: string) => `/v1/entities/${encodeURIComponent(type)}`;

export const listEntities = (type: string, opts: { q?: string; after?: string; limit?: number } = {}) => {
	const qs = new URLSearchParams();
	if (opts.q) qs.set('q', opts.q);
	if (opts.after) qs.set('after', opts.after);
	if (opts.limit) qs.set('limit', String(opts.limit));
	const s = qs.toString();
	return request<{ items: EntityRow[]; next: string | null }>('GET', s ? `${ent(type)}?${s}` : ent(type));
};
export const getEntity = (type: string, id: string) =>
	request<EntityRow>('GET', `${ent(type)}/${encodeURIComponent(id)}`);
export const createEntity = (type: string, data: Record<string, unknown>) =>
	request<{ id: string; version: number }>('POST', ent(type), { data });
export const updateEntity = (type: string, id: string, data: Record<string, unknown>, version: number) =>
	request<{ version: number }>('PUT', `${ent(type)}/${encodeURIComponent(id)}`, { data, version });
export const deleteEntity = (type: string, id: string, version: number) =>
	request<void>('DELETE', `${ent(type)}/${encodeURIComponent(id)}?version=${version}`);

export const revisions = (type: string, id: string) =>
	request<{ items: Revision[] }>('GET', `${ent(type)}/${encodeURIComponent(id)}/revisions`).then(
		(r) => r.items
	);

/** Runs a registered command (`POST /v1/commands/{name}`); the body is its input. */
export const runCommand = <T = Record<string, unknown>>(name: string, input: unknown) =>
	request<T>('POST', `/v1/commands/${encodeURIComponent(name)}`, input);

export const chat = (text: string, conversationId?: string | null) =>
	request<ChatReply>('POST', '/v1/agent/chat', {
		text,
		...(conversationId ? { conversation_id: conversationId } : {})
	});
export const conversation = (id: string) =>
	request<{ messages: ChatMessage[] }>('GET', `/v1/agent/conversations/${encodeURIComponent(id)}`);
export const changesets = (status?: string) =>
	request<ChangesetView[] | { items: ChangesetView[] }>(
		'GET',
		status ? `/v1/changesets?status=${encodeURIComponent(status)}` : '/v1/changesets'
	).then((r) => (Array.isArray(r) ? r : r.items));
export const changeset = (id: string) =>
	request<ChangesetView>('GET', `/v1/changesets/${encodeURIComponent(id)}`);
export const approveChangeset = (id: string) =>
	request<ChangesetView>('POST', `/v1/changesets/${encodeURIComponent(id)}/approve`);
export const rejectChangeset = (id: string) =>
	request<ChangesetView>('POST', `/v1/changesets/${encodeURIComponent(id)}/reject`);
export const previewUrl = (id: string, pageId: string) =>
	`/v1/changesets/${encodeURIComponent(id)}/preview/${encodeURIComponent(pageId)}`;

export interface AnalyticsReport {
	days: number;
	total: number;
	per_day: { day: string; views: number }[];
	top_pages: { path: string; views: number }[];
	top_referrers: { host: string; views: number }[];
	dropped: number;
}
export const analytics = (days: 7 | 30 | 90) =>
	request<AnalyticsReport>('GET', `/v1/analytics?days=${days}`);

export interface TopupStart {
	intent_id: string;
	track_id: string;
	redirect_url: string;
}
/** Opens a wallet top-up payment; returns the gateway page to send the payer to. */
export const topup = (amountRial: number) =>
	request<TopupStart>('POST', '/v1/wallet/topup', { amount_rial: amountRial });

export const wallet = () => request<WalletStatus>('GET', '/v1/wallet');
export const walletLedger = (before?: number | null, limit = 50) => {
	const qs = new URLSearchParams({ limit: String(limit) });
	if (before) qs.set('before', String(before));
	return request<{ items: LedgerEntry[]; next: number | null }>('GET', `/v1/wallet/ledger?${qs}`);
};

/** An outgoing message that failed for good (H0-9). Never its text. */
export interface OutboxFailure {
	id: string;
	channel: string;
	/** Masked: the last three characters only. */
	recipient: string;
	created_at: string;
	failed_at: string;
	attempts: number;
	/** The provider's error, with personal data replaced (English, for support). */
	error: string | null;
	/** False once retention removed the text. */
	retryable: boolean;
}
export const outboxFailures = (limit = 50) =>
	request<{ items: OutboxFailure[]; total: number }>('GET', `/v1/outbox/failures?limit=${limit}`);
/** Queues a failed message again (`outbox.retry`, owner only). */
export const retryOutbox = (id: string) => runCommand<{ id: string; status: string }>('outbox.retry', { id });
