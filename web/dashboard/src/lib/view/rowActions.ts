/**
 * What a screen lets a person do with one row of a list (#852). The route
 * that mounts the screen puts this in context; the document itself carries
 * no action, so a list drawn anywhere else has none. The command behind it
 * still checks who may run it.
 */
export interface RowAction {
	/** The button's word. */
	label: string;
	/** What it does to which row, for a screen reader. */
	name: string;
	run: () => void;
}

/** By the row's key; nothing for a row that offers no action. */
export type RowActions = (key: string) => RowAction | undefined;

export const ROW_ACTIONS = Symbol('row-actions');
