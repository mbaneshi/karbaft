import type { PressWords } from '$lib/view/press';
import { CLOSED } from './messages';

/** The commands of this page a document's button may run; their facts stand in press.json. */
export const PRESS: Record<string, PressWords> = {
	'availability_override.delete': {
		name: () => CLOSED.removeName,
		after: () => CLOSED.removeSure,
		yes: () => CLOSED.removeYes,
		// The days, closed or open, and for whom: two entries may begin on one day.
		about: (c) => {
			const said = (k: string) => (c[k]?.state === 'value' && c[k].value ? String(c[k].value) : '');
			const days = said('from') === said('until') ? said('from') : CLOSED.range(said('from'), said('until'));
			return [days, said('kind'), said('calendar') || said('scope')].join(' · ');
		}
	}
};
