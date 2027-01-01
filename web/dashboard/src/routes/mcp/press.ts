import type { PressWords } from '$lib/view/press';
import { MCP } from './messages';

/** The commands of this page a document's button may run; their facts stand in press.json. */
export const PRESS: Record<string, PressWords> = {
	'mcp.key.revoke': { name: () => MCP.revokeName, after: () => MCP.revokeSure, yes: () => MCP.revokeYes }
};
