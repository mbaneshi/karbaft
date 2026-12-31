import { goto } from '$app/navigation';
import { base } from '$app/paths';
import { may as allows } from '$lib/session.svelte';

/** What a `view-action` node says. */
export interface Action {
	label: string;
	/** An address of this dashboard, never another host; `{{item.id}}` is the row's. */
	href: string;
	may?: string;
	icon?: string;
	/** A head's button, a link in its place, or a quiet button: for a way to a neighbouring screen. */
	look?: 'button' | 'link' | 'quiet';
}

/**
 * Whether this person is offered it. An action that needs a right leads to a
 * write, so a screen that is only read draws none.
 */
export const offered = (a: Action, readOnly: boolean) => !a.may || (!readOnly && allows(a.may));

export const go = (a: Action, id = '') => void goto(`${base}${a.href.replace('{{item.id}}', encodeURIComponent(id))}`);
