import { request } from './core';
import { runCommand } from './commands';

/** An access key of the signed-in person (#459). Never the key itself. */
export interface McpKey {
	id: string;
	label: string;
	created_at: string;
	expires_at: string;
	last_used_at: string | null;
	/** The record types the key is limited to; absent or null for no limit. */
	types?: string[] | null;
	/** The calls a key for programs may make; absent or null for an assistant key. */
	api?: string[] | null;
}

/** A new key: `key` is returned this once and never again. */
export interface NewMcpKey {
	id: string;
	key: string;
	expires_at: string;
}

/** A record type a key can reach, and what an outside agent may do with it. */
export interface McpType {
	type: string;
	label: string;
	read: boolean;
	propose: boolean;
}

export const mcpKeys = () => runCommand<{ keys: McpKey[] }>('mcp.key.list', {});
/** `types` left out: every record type the site offers agents. */
export const createMcpKey = (label: string, types?: string[]) =>
	runCommand<NewMcpKey>('mcp.key.create', types ? { label, types } : { label });
export const revokeMcpKey = (id: string) => runCommand<{ revoked: boolean }>('mcp.key.revoke', { id });
export const mcpTypes = () => request<{ items: McpType[] }>('GET', '/v1/mcp/types');

/** One call a key for programs can be given; `waits`: it waits for the owner's approval. */
export interface ApiName {
	name: string;
	label: string;
	waits: boolean;
}

export const apiNames = () => request<{ items: ApiName[] }>('GET', '/v1/api/names');

/** A key for programs: exactly these calls, over plain HTTP. */
export const createApiKey = (label: string, api: string[]) => runCommand<NewMcpKey>('mcp.key.create', { label, api });
