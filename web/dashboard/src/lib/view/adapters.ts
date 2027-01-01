/**
 * From a view node and its read's answer to the component's props (UI
 * primitives stage 6b-1). Function props are never in a node: they come
 * from the read. `null` draws nothing.
 */
import { KIT } from '$lib/messages/kit';
import type { ViewNode } from '$lib/api/views';
import { READ, type Item, type ReadState, type RecordsSource } from './reads';

export type ReadAnswer =
	| { state: 'none' }
	| { state: 'pending' }
	| { state: 'error'; message: string; off?: boolean }
	| { state: 'item'; item: Item }
	| { state: 'records'; source: RecordsSource }
	| { state: 'items'; items: Item[] };

export type Props = Record<string, unknown>;

const PATH = /^\{\{item\.([a-z][a-z0-9_]*)\}\}$/;

/** The node's props, each whole `{{item.x}}` replaced by the item's `x`. */
export function resolve(props: Props | undefined, item?: Item): Props {
	const out: Props = {};
	for (const [k, v] of Object.entries(props ?? {})) {
		const m = typeof v === 'string' ? PATH.exec(v) : null;
		out[k] = m ? item?.[m[1]] : v;
	}
	return out;
}

/** Leaves out undefined values, so a component's own defaults apply. */
export function defined(p: Props): Props {
	return Object.fromEntries(Object.entries(p).filter(([, v]) => v !== undefined));
}

const itemOf = (a: ReadAnswer) => (a.state === 'item' ? a.item : undefined);

/** stat-card and the charts: props as they are after path replacement. */
export function plain(node: ViewNode, a: ReadAnswer): Props | null {
	if (a.state === 'pending' || a.state === 'error') return null;
	const p = resolve(node.props, itemOf(a));
	// a block whose number has not arrived is not drawn
	if (p.value === undefined && PATH.test(String(node.props?.value))) return null;
	return defined(p);
}

/** report-panel: its own loading and error states. */
export function report(node: ViewNode, a: ReadAnswer): Props | null {
	const p = defined(resolve(node.props, itemOf(a)));
	if (a.state === 'pending') return { ...p, data: null, status: 'loading' };
	if (a.state === 'error') return { ...p, data: null, status: 'error', error: a.message };
	// Where the screen handed over its read's state, the panel shows it itself.
	const read = a.state === 'item' ? (a.item[READ] as ReadState | undefined) : undefined;
	return read ? { ...p, status: read.status, error: read.error, onretry: read.retry } : p;
}

const never = () => new Promise<never>(() => {});

export function dataTable(node: ViewNode, a: ReadAnswer): Props | null {
	const p = node.props ?? {};
	const held = node.children?.filter((c) => c.type === 'view-action').map((c) => (c.on ? { ...c.props, press: c.on.press } : c.props));
	const own = { label: p.label, look: p.look, pageSize: p.pageSize, selectable: p.selectable, tools: p.tools, emptyTitle: p.emptyTitle, emptyText: p.emptyText, emptyIcon: p.emptyIcon, actions: held?.length ? held : undefined };
	if (a.state === 'pending') return defined({ ...own, columns: [], load: never });
	if (a.state !== 'records') return null;
	const s = a.source;
	// The document names the columns and their order; a named one is open, even one a list keeps closed.
	const wanted = (Array.isArray(p.columns) ? p.columns : []) as (string | { field: string; label?: string })[];
	const named: typeof s.entity.columns = [];
	const unknown: string[] = [];
	for (const w of wanted) {
		const { field, label } = typeof w === 'string' ? { field: w, label: undefined } : w;
		const c = s.entity.columns.find((c) => c.key === field);
		if (!c) unknown.push(field);
		else if (!named.some((n) => n.key === field)) named.push(label ? { ...c, label } : c);
	}
	// A wrong name is said, not passed over: the list would look whole without it.
	if (unknown.length) {
		const load = () => Promise.reject(new Error(KIT.unknownColumns(unknown.join('، '))));
		return defined({ ...own, columns: s.entity.columns, load });
	}
	const columns = named.length ? [...named, ...s.entity.columns.filter((c) => !named.some((n) => n.key === c.key))] : s.entity.columns;
	const visible = named.length ? named.map((c) => c.key) : undefined;
	const search = p.search === true ? s.searches : undefined;
	// What is typed replaces the document's own search, so a narrowed list would open with one letter.
	if (search && node.bind?.where?.q) {
		const load = () => Promise.reject(new Error(KIT.searchAndQ));
		return defined({ ...own, columns, visible, load });
	}
	const filter = typeof p.filter === 'string' ? s.narrow?.(p.filter) : undefined;
	// A field that cannot filter is said: the list would look whole under its name.
	if (typeof p.filter === 'string' && s.narrow && !filter) {
		const load = () => Promise.reject(new Error(KIT.cannotFilter(String(p.filter))));
		return defined({ ...own, columns, visible, load });
	}
	return defined({ ...own, columns, visible, named: s.named, load: s.load, reveal: s.revealSlot, search, filter, wraps: s.wraps });
}

/**
 * A screen document reaches no delete (only the gallery's samples keep theirs): a removal waits for a second yes, and
 * until the server asks for it the part drawn from a document has no button.
 */
const kept = ({ entity: e, sample }: RecordsSource) => (sample ? e : { ...e, commands: { ...e.commands, delete: undefined } });

export function listDetail(node: ViewNode, a: ReadAnswer): Props | null {
	if (a.state !== 'records') return null;
	const p = node.props ?? {};
	const s = a.source;
	return defined({
		entity: kept(s),
		pageSize: p.pageSize ?? s.pageSize,
		load: s.load,
		loadRow: s.loadRow,
		loadHistory: s.loadHistory,
		reveal: s.reveal,
		loadValue: s.loadValue,
		run: s.run,
		link: s.link,
		searchable: p.searchable,
		idPrefix: p.idPrefix,
		openKey: p.openKey,
		filters: s.filters,
		actions: s.actions
	});
}

export function entityForm(node: ViewNode, a: ReadAnswer): Props | null {
	if (a.state !== 'records') return null;
	const s = a.source;
	const row = s.row ? { id: s.row.id, version: s.row.version, value: s.row.value, title: s.row.title } : {};
	return defined({ entity: kept(s), run: s.run, ...row, idPrefix: node.props?.idPrefix });
}

/** The head's words; over a row, what names that row, whatever became of the read. */
export function viewHead(node: ViewNode, a: ReadAnswer): Props {
	const own = node.props ?? {};
	if (!node.bind?.where?.key) return own;
	if (a.state === 'pending') return { ...own, pending: true };
	if (a.state !== 'records' || !a.source.row) return own;
	const e = a.source.entity;
	// Without words of its own the line under a record's name is what kind of record it is.
	return { description: e.label, ...own, record: { id: a.source.row.id, version: a.source.row.version, value: a.source.row.value, title_field: e.titleColumn, schema: e.schema } };
}

export function recordView(node: ViewNode, a: ReadAnswer): Props | null {
	if (a.state !== 'records') return null;
	const e = a.source.entity;
	const info = { type: node.bind?.where?.type, label: e.label, label_plural: e.labelPlural, title_field: e.titleColumn, schema: e.schema };
	return defined({ type: info.type, info, row: a.source.row, locked: a.source.locked, keep: node.props?.keep });
}

/** view-stack and view-grid: their named steps; the children are drawn by the tree. */
export function layout(node: ViewNode, a: ReadAnswer): Props | null {
	// A bound layout must not draw its children once while its repeat read is
	// pending, and an error must reach ViewNode's shared error panel. Without
	// this guard an error was hidden by the layout and its child was rendered
	// once with no item.
	if (a.state === 'pending' || a.state === 'error') return null;
	return defined({ ...(node.props ?? {}) });
}
