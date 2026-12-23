import { allowed } from '$lib/menu';

/** What the signed-in person holds, set by the shell before any screen draws. */
export const session = $state<{ perms: string[] }>({ perms: [] });

/**
 * Whether to offer an action. Before the shell has asked (and in a screen's
 * own tests) it is offered; the server decides every time all the same.
 */
export const may = (permission: string) => session.perms.length === 0 || allowed(session.perms, permission);
