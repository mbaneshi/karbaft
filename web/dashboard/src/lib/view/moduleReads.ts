/**
 * A module's declared read (`GET /v1/reads/{name}`) as a view's item: the
 * fields of its one value, and each of its row lists by name, which is what
 * the server lists as the read's fields. No format is known of them yet, so
 * a value is drawn as it comes. The route keeps the right and the module's
 * switch.
 */
import { NETWORK_ERROR, Problem } from '$lib/api';
import { screenRead } from '$lib/api/reads';
import { views, type ReadInfo, type ViewBind } from '$lib/api/views';
import { problemMessage } from '$lib/messages';
import type { Item } from './reads';

export const MODULE_ROUTE = 'GET /v1/reads/{name}';

/** A route's refusal in its own words; anything else is the connection. */
const refused = <T>(p: Promise<T>): Promise<T> =>
	p.catch((e: unknown) => {
		throw new Error(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	});

/** One drawing asks for the list of declared reads once, however many blocks. */
export function moduleReads(): (bind: ViewBind) => Promise<Item> {
	let listed: Promise<ReadInfo[]> | undefined;
	return async (bind) => {
		// A declared read is `<module>.<name>`; nothing else is worth asking about.
		if (!/^[a-z0-9_]+\.[a-z0-9_.]+$/.test(bind.from)) throw new Error(`no read ${bind.from}`);
		listed ??= refused(views()).then((v) => v?.reads ?? []);
		const known = (await listed).some((r) => r.name === bind.from && r.route === MODULE_ROUTE);
		if (!known) throw new Error(`no read ${bind.from}`);
		const answer = await refused(screenRead<Record<string, unknown>>(bind.from, bind.where));
		const item: Item = {};
		for (const [key, part] of Object.entries(answer)) {
			if (Array.isArray(part)) item[key] = part;
			// The one value; absent (null) it gives none of its fields.
			else if (part !== null) Object.assign(item, part);
		}
		return item;
	};
}
