import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';

// A deal's value is minor units of the site's currency: toman on a rial site, as ever. The currency
// comes apart from the deals and may not come at all: until then the value is unknown, never a guess.
export const money = (minor: unknown) =>
	typeof minor !== 'number' ? '' : session.currency ? showAmount(minor, session.currency) : MONEY.unknown;
