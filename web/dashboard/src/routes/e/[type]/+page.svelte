<script lang="ts">
	import { rowTitle } from '$lib/entityTitle';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { listEntities } from '$lib/api/entities';
	import { may } from '$lib/session.svelte';
	import { modules } from '$lib/api/modules';
	import { readOnly, usable } from '$lib/moduleState';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, EmptyState, ErrorPanel, Link, PageHeader, Skeleton, TextField } from '$lib/components';
	import { DataTable, type TableColumn, type TableQuery } from '$lib/components/data';
	import RowPanel from './RowPanel.svelte';
	import NewFromTemplate from '$lib/widgets/NewFromTemplate.svelte';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import type { Row } from '$lib/api/daftar';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import { enumOptions, orderedFields } from '$lib/schemaFields';
	import { UI } from '$lib/messages/ui';
	import { GUIDE_UI, guideFor } from '$lib/messages/guides';

	/**
	 * The list of one entity type (pages, posts, FAQ, module entities) on the
	 * kit: search, a data table with Jalali "last changed" (sortable on the
	 * server), keyset pages, and an empty state with a "new" action. A row
	 * opens the editor, and so does its edit (pencil) button.
	 * The subtitle is the screen's one-line description (its guide's `why`,
	 * the same line as the menu entry's, #177), and the empty list teaches:
	 * what goes here, an example, and one button to add the first one.
	 */
	let info = $state<EntityInfo | null>(null);
	let failure = $state('');
	/** The module's period ended or was never renewed: its rows are read, not changed. */
	let locked = $state(false);
	let typed = $state('');
	let q = $state('');
	let attempt = $state(0);
	let timer: ReturnType<typeof setTimeout> | undefined;
	/** The rows on screen, so a click on a cell can open its row. */
	let shown: Row[] = [];

	const type = $derived(page.params.type ?? '');
	/** `?status=new`: only the rows of that status, as a link from a message asks (the morning brief). */
	const wanted = $derived(page.url?.searchParams.get('status') ?? '');
	const statusField = $derived(info?.schema?.properties?.status as { enum?: string[]; 'x-labels'?: string[] } | undefined);
	const only = $derived(statusField?.enum?.includes(wanted) ? wanted : '');
	const guide = $derived(guideFor(`/e/${type}`));
	const writes = $derived(may(`${type}:write`));

	$effect(() => {
		const t = type;
		void attempt;
		info = null;
		failure = '';
		typed = q = '';
		modules().then(
			(mods) => {
				const owner = mods.filter(usable).find((m) => m.entities.some((e) => e.type === t));
				locked = !!owner && readOnly(owner);
				info = owner?.entities.find((e) => e.type === t) ?? null;
				if (!info) failure = ENTITIES.notFound;
			},
			(e) => (failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});

	const hasPublished = $derived(info?.schema?.properties?.published?.type === 'boolean');
	/** Visible `x-ref` fields: each gets a column showing the target's title. */
	const refFields = $derived(orderedFields(info?.schema ?? {}).filter(([, f]) => f['x-ref']));
	/** Choices the system writes (`readOnly` enums, a check's result): each gets a column. */
	const stateFields = $derived(orderedFields(info?.schema ?? {}).filter(([, f]) => f.readOnly && f.enum));
	/** `{id: title}` of the referenced rows on the current page (from the list response). */
	let refTitles: Record<string, string> = {};

	const columns = $derived<TableColumn[]>([
		{ key: 'title', label: ENTITIES.colTitle, kind: 'text' },
		...refFields.map(([name, f]) => ({ key: `ref:${name}`, label: f['x-label'] ?? name, kind: 'text' as const })),
		...(hasPublished ? [{ key: 'status', label: ENTITIES.colStatus, kind: 'text' as const }] : []),
		...stateFields.map(([name, f]) => ({ key: `state:${name}`, label: f['x-label'] ?? name, kind: 'text' as const })),
		{ key: 'updated_at', label: ENTITIES.colUpdated, kind: 'datetime', sortable: true }
	]);

	function titleOf(r: EntityRow): string {
		return rowTitle(info, r.data) ?? String((info ? r.data[info.title_field] : undefined) ?? r.id);
	}

	function refTitle(v: unknown): string | null {
		if (typeof v !== 'string' || v === '') return null;
		return refTitles[v] ?? UI.refRemoved;
	}

	function toRow(r: EntityRow): Row {
		return {
			key: r.id,
			version: r.version,
			cells: {
				title: { state: 'value', value: titleOf(r) },
				status: { state: 'value', value: r.data.published === true ? ENTITIES.published : ENTITIES.draft },
				...Object.fromEntries(refFields.map(([name]) => [`ref:${name}`, { state: 'value' as const, value: refTitle(r.data[name]) }])),
				...Object.fromEntries(
					stateFields.map(([name, f]) => [`state:${name}`, { state: 'value' as const, value: enumOptions(f).find((o) => o.value === r.data[name])?.label ?? null }])
				),
				updated_at: { state: 'value', value: r.updated_at ?? null }
			}
		};
	}

	const load = $derived.by(() => {
		const t = type;
		const search = q;
		const status = only;
		return async (tq: TableQuery) => {
			try {
				if (status) {
					const all = await listStatus(t, status, search, tq);
					const from = Number(tq.after ?? 0);
					const to = from + (tq.limit ?? all.length);
					const rows = all.slice(from, to).map(toRow);
					shown = rows;
					return { rows, next: to < all.length ? String(to) : null };
				}
				const res = await listEntities(t, {
					q: search || undefined,
					after: tq.after,
					limit: tq.limit,
					...(tq.sort === 'updated_at' ? { sort: 'updated_at' as const, desc: !!tq.desc } : {})
				});
				refTitles = res.ref_titles ?? {};
				const rows = res.items.map(toRow);
				shown = rows;
				return { rows, next: res.next };
			} catch (e) {
				throw new Error(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
			}
		};
	});

	/** The list API has no status filter: every page is read, then filtered here. */
	async function listStatus(t: string, status: string, search: string, tq: TableQuery): Promise<EntityRow[]> {
		const found: EntityRow[] = [];
		const titles: Record<string, string> = {};
		let after: string | undefined;
		do {
			const res = await listEntities(t, {
				q: search || undefined,
				after,
				limit: 200,
				...(tq.sort === 'updated_at' ? { sort: 'updated_at' as const, desc: !!tq.desc } : {})
			});
			found.push(...res.items.filter((r) => (r.data.status ?? 'new') === status));
			Object.assign(titles, res.ref_titles ?? {});
			after = res.next ?? undefined;
		} while (after);
		refTitles = titles;
		return found;
	}

	function onsearch() {
		clearTimeout(timer);
		timer = setTimeout(() => (q = typed.trim()), 300);
	}
	function applyNow(e: SubmitEvent) {
		e.preventDefault();
		clearTimeout(timer);
		q = typed.trim();
	}
	function clearSearch() {
		clearTimeout(timer);
		typed = q = '';
	}

	const editHref = (id: string) => `${base}/e/${type}/${encodeURIComponent(id)}`;
	/** The row shown beside the list, and a counter that reloads the list after a change. */
	let panel = $state<string | null>(null);
	let reloads = $state(0);
	$effect(() => {
		void type;
		panel = null;
	});

	// Beside the list only where there is room, and only for types the panel shows in full.
	function open(r: Row) {
		const wide = typeof matchMedia === 'function' && matchMedia('(min-width: 48rem)').matches;
		// Services and providers show inherited site defaults only on the full page.
		const full = !!info?.schema?.properties?.doc || type === 'service' || type === 'provider';
		if (wide && !full && !locked) panel = r.key;
		else void goto(editHref(r.key));
	}

	/** «/» searches and «N» starts a new row; `code` is the physical key, so any layout works. */
	function shortcut(e: KeyboardEvent) {
		if (!info || panel || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
		const t = e.target;
		if (t instanceof Element && t.closest('input, textarea, select, [contenteditable], [role="dialog"], [role="combobox"]')) return;
		if (e.code === 'Slash') {
			e.preventDefault();
			document.getElementById('entity-search')?.focus();
		} else if (e.code === 'KeyN' && !locked && writes) {
			e.preventDefault();
			void goto(`${base}/e/${type}/new`);
		}
	}

	// A click on a cell opens its row too (Enter does it from the keyboard).
	function onclick(e: MouseEvent) {
		const t = e.target as HTMLElement;
		if (t.closest('button, a, input, select, textarea, label')) return;
		const cell = t.closest<HTMLElement>('td[data-r]');
		const r = cell ? Number(cell.dataset.r) : 0;
		if (r > 0 && shown[r - 1]) void open(shown[r - 1]);
	}
</script>

<svelte:window onkeydown={shortcut} />

{#if failure}
	<PageHeader title={info?.label_plural ?? ENTITIES.notFound} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !info}
	<Skeleton lines={6} />
{:else}
	<PageHeader title={info.label_plural} description={ENTITIES.intros[type] ?? guide?.why ?? ENTITIES.intro(info.label_plural)}>
		{#snippet actions()}
			{#if writes && !locked}
				{#if type === 'page'}<NewFromTemplate />{/if}
				<Button variant="primary" icon="plus" onclick={() => goto(`${base}/e/${type}/new`)}>{ENTITIES.create(info!.label)}</Button>
			{/if}
		{/snippet}
	</PageHeader>

	{#if only}
		<p class="only" role="status">
			{ENTITIES.onlyStatus(statusField?.['x-labels']?.[statusField.enum?.indexOf(only) ?? -1] ?? only)}
			<Link href="{base}/e/{type}">{ENTITIES.showAll}</Link>
		</p>
	{/if}

	<form class="search" role="search" aria-label={ENTITIES.searchIn(info.label_plural)} onsubmit={applyNow}>
		<TextField id="entity-search" type="search" label={ENTITIES.search} hint={ENTITIES.searchHint} bind:value={typed} oninput={onsearch} />
	</form>

	{#snippet empty()}
		{#if q}
			<EmptyState title={ENTITIES.noMatch(q)} text={ENTITIES.noMatchText} icon="search">
				{#snippet action()}<Button onclick={clearSearch}>{ENTITIES.clearSearch}</Button>{/snippet}
			</EmptyState>
		{:else}
			<EmptyState
				title={ENTITIES.emptyTitle(info!.label)}
				text={locked ? undefined : guide ? `${GUIDE_UI.example} ${guide.example} ${ENTITIES.emptyText}` : ENTITIES.emptyText}
				icon="empty"
			>
				{#snippet action()}
					{#if writes && !locked}<Button variant="primary" icon="plus" onclick={() => goto(`${base}/e/${type}/new`)}>{ENTITIES.createFirst(info!.label)}</Button>{/if}
				{/snippet}
			</EmptyState>
		{/if}
	{/snippet}

	{#snippet rowAction({ row, name }: { row: Row; name: string })}
		<Button variant="quiet" icon="pencil" aria-label={ENTITIES.edit(name)} title={ENTITIES.edit(name)} onclick={() => goto(editHref(row.key))} />
	{/snippet}

	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		{#key `${type}|${q}`}
			<DataTable
				label={info.label_plural}
				{columns}
				reload={reloads}
				{load}
				pageSize={25}
				tools={false}
				{empty}
				rowAction={locked ? undefined : rowAction}
				rowActionLabel={ENTITIES.colActions}
				onrowopen={open}
			/>
		{/key}
	</div>

	{#if panel}
		<RowPanel {info} id={panel} onclose={() => (panel = null)} onsaved={() => reloads++} />
	{/if}
{/if}

<style>
	.search {
		max-inline-size: 24rem;
	}
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
