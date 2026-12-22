/** The menu's count of new orders: `shop_order.waiting`, which answers numbers only. */
import { runCommand } from '$lib/api/commands';
import type { MenuCount } from '$lib/menu';
import { ORDERS } from './messages';

/** Each ask is an entry in the site's event log, so the menu's redraws share one answer. */
export const FRESH_MS = 30_000;

let waiting = $state(0);
let asked = -Infinity;
let seq = 0;

/** Asks again now: an order has just moved, or its list was opened. */
export function refreshWaiting(): void {
	asked = Date.now();
	const mine = ++seq;
	runCommand<{ new?: number } | undefined>('shop_order.waiting', {}).then(
		(r) => {
			if (mine === seq) waiting = typeof r?.new === 'number' ? r.new : 0;
		},
		() => {
			// The menu works without its number.
			if (mine === seq) waiting = 0;
		}
	);
}

export const newOrders: MenuCount = {
	load() {
		if (Date.now() - asked >= FRESH_MS) refreshWaiting();
	},
	value: () => waiting,
	label: (n) => ORDERS.newOrders(n)
};
