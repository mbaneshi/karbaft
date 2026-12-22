/**
 * Reading an answer's view (UI primitives stage 6b-3): a reply of the
 * assistant may carry a view tree, drawn under it with nothing around it
 * that has already loaded its data. So the tree's reads are asked here,
 * each distinct one once and all together, before anything is drawn: one
 * request where several nodes share a read, one waiting state, one failed
 * state. The reads are the declared ones, called as the signed-in person;
 * what they hand an answer is read only.
 */
import { Problem } from '$lib/api';
import type { ViewBind, ViewNode } from '$lib/api/views';
import { problemMessage } from '$lib/messages';
import { AGENT } from '$lib/messages/agent';
import type { Item, ReadProvider, RecordsSource } from './reads';
import { VIEWS } from './registry';

/** One read a tree asks: what kind of answer, the bind, and a key that names it. */
export type Ask = { kind: 'item' | 'records' | 'items'; bind: ViewBind; key: string };

/** The kind, `from`, the filters in the order of their names, and the limit. */
function bindKey(kind: Ask['kind'], bind: ViewBind): string {
	const where = Object.keys(bind.where ?? {})
		.sort()
		.map((k) => [k, bind.where?.[k]]);
	return JSON.stringify([kind, bind.from, where, bind.limit ?? null]);
}

/** Each distinct read of the tree, once. What a node asks is its renderer's, as `ViewNode` decides it. */
export function bindsOf(root: ViewNode): Ask[] {
	const asks = new Map<string, Ask>();
	const walk = (node: ViewNode) => {
		const r = VIEWS[node.type];
		if (r && node.bind) {
			const kind = r.container ? 'items' : r.takes === 'records' ? 'records' : 'item';
			const key = bindKey(kind, node.bind);
			if (!asks.has(key)) asks.set(key, { kind, bind: node.bind, key });
		}
		for (const c of node.children ?? []) walk(c);
	};
	walk(root);
	return [...asks.values()];
}

export type Loaded = { state: 'ready'; reads: ReadProvider; empty: boolean } | { state: 'failed'; message: string };

/** One read, as a promise: a provider that throws or has nothing for it rejects. */
async function ask(reads: ReadProvider, a: Ask): Promise<unknown> {
	const got = await (a.kind === 'item' ? reads.item(a.bind) : a.kind === 'records' ? reads.records(a.bind) : reads.items(a.bind));
	if (got === undefined) throw new Error(`answer: nothing for ${a.bind.from}`);
	return got;
}

/**
 * True when the tree reads something and every read came back with nothing
 * to show: no item of a repeat, or the overview of a period with no view
 * and no visitor. A records read is never counted: the table draws its own
 * rows and its own empty state. A read this does not know is never empty.
 */
function isEmpty(asks: Ask[], answers: Map<string, unknown>): boolean {
	if (asks.length === 0) return false;
	return asks.every((a) => {
		const got = answers.get(a.key);
		if (a.kind === 'items') return Array.isArray(got) && got.length === 0;
		if (a.kind === 'item' && a.bind.from === 'bazdid.overview') return !(got as Item).views && !(got as Item).visitors;
		return false;
	});
}

/** Asks every distinct read once and waits for all of them. */
export async function loadAnswer(root: ViewNode, reads: ReadProvider): Promise<Loaded> {
	const asks = bindsOf(root);
	const settled = await Promise.allSettled(asks.map((a) => ask(reads, a)));
	const answers = new Map<string, unknown>();
	for (const [i, s] of settled.entries()) {
		// The route's own words for a refusal (403 included); one sentence for anything else.
		if (s.status === 'rejected') return { state: 'failed', message: s.reason instanceof Problem ? problemMessage(s.reason) : AGENT.viewFailed };
		answers.set(asks[i].key, s.value);
	}
	return { state: 'ready', reads: loadedReads(answers), empty: isEmpty(asks, answers) };
}

/** A provider that answers at once from what `loadAnswer` got, so no node waits or fails by itself. */
export function loadedReads(answers: Map<string, unknown>): ReadProvider {
	const got = (kind: Ask['kind'], bind: ViewBind) => {
		const key = bindKey(kind, bind);
		if (!answers.has(key)) throw new Error(`answer: ${bind.from} was not loaded`);
		return answers.get(key);
	};
	return {
		item: (bind) => got('item', bind) as Item,
		records: (bind) => got('records', bind) as RecordsSource,
		items: (bind) => got('items', bind) as Item[]
	};
}

/** What an answer may take from a records read: the description and the list, nothing a person acts with. */
function listOnly(s: RecordsSource): RecordsSource {
	return {
		entity: { ...s.entity, commands: {} },
		load: s.load,
		...(s.pageSize === undefined ? {} : { pageSize: s.pageSize }),
		...(s.filters ? { filters: s.filters } : {})
	};
}

/**
 * The same reads without a command runner, a value loader or a reveal: a
 * view in an answer cannot run a command, open a record for editing or
 * reveal a masked cell. To edit or reveal, the person opens the screen made
 * for it.
 */
export function readOnly(reads: ReadProvider): ReadProvider {
	return {
		item: (bind) => reads.item(bind),
		items: (bind) => reads.items(bind),
		records(bind) {
			const source = reads.records(bind);
			return source instanceof Promise ? source.then(listOnly) : listOnly(source);
		}
	};
}
