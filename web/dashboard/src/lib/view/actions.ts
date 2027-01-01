import { goto } from '$app/navigation';
import { base } from '$app/paths';
import { may as allows } from '$lib/session.svelte';
import type { Press } from './press';

/** What a `view-action` node says. */
export interface Action {
	label: string;
	/** An address of this dashboard, never another host; `{{item.id}}` is the row's. */
	href?: string;
	/** Instead of an address: a command this row's button runs, after asking. */
	press?: Press;
	/** Instead of an address: what a view of this screen answers, in the head only. */
	asks?: 'upload' | 'new';
	may?: string;
	icon?: string;
	/** A head's quiet link rather than its button; on a row, the row's own name. */
	look?: 'button' | 'link' | 'secondary';
}

/**
 * Whether this person is offered it. An action that needs a right leads to a
 * write, so a screen that is only read draws none.
 */
export const offered = (a: Action, readOnly: boolean) => !a.may || (!readOnly && allows(a.may));

export const addressOf = (a: Action, id = '') => `${base}${a.href!.replace('{{item.id}}', encodeURIComponent(id))}`;

export const go = (a: Action, id = '') => void goto(addressOf(a, id));
