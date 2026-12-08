import { request } from './core';
import type { ChangesetView, ChatMessage, ChatReply } from '$lib/types';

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
