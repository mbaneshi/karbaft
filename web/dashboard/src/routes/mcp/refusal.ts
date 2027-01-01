import { NETWORK_ERROR, Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
import { MCP, MCP_ERRORS } from './messages';

/** A refusal of the keys' routes, in this page's words. */
export function message(e: unknown): string {
	if (!(e instanceof Problem)) return NETWORK_ERROR;
	if (e.code === 'module.disabled') return MCP.off;
	for (const code of Object.values(e.error_codes ?? {})) {
		if (MCP_ERRORS[code]) return MCP_ERRORS[code];
	}
	return problemMessage(e);
}
