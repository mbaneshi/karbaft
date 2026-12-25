import { allowed } from '$lib/menu';

/** What the signed-in person holds, set by the shell before any screen draws. */
export const session = $state<{ perms: string[] }>({ perms: [] });

/**
 * Whether to offer an action. Before the shell has asked (and in a screen's
 * own tests) it is offered; the server decides every time all the same.
 */
export const may = (permission: string) => session.perms.length === 0 || allowed(session.perms, permission);

/** The record types whose delete is a permission of its own on the server (`Entity::DELETE_APART`). */
const DELETE_APART = ['shop_order'];
export const mayDelete = (type: string) => may(`${type}:${DELETE_APART.includes(type) ? 'delete' : 'write'}`);
