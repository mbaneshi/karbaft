import { faDigits } from '$lib/components/digits';
import { isForeign, showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import { CRM } from './messages';

// Stored in rials (ADR 0003); shown in toman.
// Opportunity values are minor units of the site's currency: toman on a rial site, as ever.
export const money = (rial: unknown) =>
	typeof rial !== 'number'
		? ''
		: isForeign(session.currency)
			? showAmount(rial, session.currency)
			: CRM.toman(faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, '٬')));
