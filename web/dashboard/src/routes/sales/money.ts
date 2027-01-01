import { faDigits } from '$lib/components/digits';
import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';

/** Stored rials as grouped toman digits (ADR 0003): for payments, which are taken on a rial site only. */
export const tomanDigits = (rial: number): string => faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, '٬'));

/**
 * A stored amount of the two sales screens, minor units of the site's
 * currency: toman on a rial site. The currency comes apart from the deals and
 * may not come at all: until then the amount is unknown, never a guess.
 */
export const amount = (minor: number): string => (session.currency ? showAmount(minor, session.currency) : MONEY.unknown);
