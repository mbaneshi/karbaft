import type { PressWords } from '$lib/view/press';
import { CLOSED } from './messages';

/** The commands of this page a document's button may run; their facts stand in press.json. */
export const PRESS: Record<string, PressWords> = {
	'availability_override.delete': { name: () => CLOSED.removeName, after: () => CLOSED.removeSure, yes: () => CLOSED.removeYes }
};
