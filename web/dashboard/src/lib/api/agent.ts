import { Problem, request } from './core';
import type { ChangesetView, ChatContext, ChatMessage, ChatReply, ConversationSummary } from '$lib/types';

/**
 * One turn. `context` tells the server what the person is looking at (a page
 * being edited). `options.views` says this caller can draw a view under the
 * reply; without it the request is as it was. `options.attachments` are the
 * ids of stored pictures the assistant reads with this message.
 */
export const chat = (text: string, conversationId?: string | null, context?: ChatContext | null, options?: { views?: boolean; attachments?: string[] }) =>
	request<ChatReply>('POST', '/v1/agent/chat', {
		text,
		...(conversationId ? { conversation_id: conversationId } : {}),
		...(context ? { context } : {}),
		...(options?.views ? { views: true } : {}),
		...(options?.attachments?.length ? { attachments: options.attachments } : {})
	});
/** The signed-in person's own newest 20 conversations, newest first. `title` is empty when nothing was typed. */
export const conversations = () => request<{ conversations: ConversationSummary[] }>('GET', '/v1/agent/conversations');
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

/** The page as approving the changeset would leave it, drawn by the public renderer (HTML). */
export async function changesetPreview(id: string, pageId: string, signal?: AbortSignal): Promise<string> {
	const res = await fetch(previewUrl(id, pageId), { credentials: 'same-origin', signal });
	if (!res.ok) {
		let code: string | undefined;
		try {
			const p: unknown = await res.json();
			if (p && typeof p === 'object' && typeof (p as { code?: unknown }).code === 'string') code = (p as { code: string }).code;
		} catch {
			// not JSON: the generic message
		}
		const generic = `خطای سرور (${res.status})`;
		throw new Problem({ status: res.status, title: generic, detail: generic, code });
	}
	return res.text();
}
