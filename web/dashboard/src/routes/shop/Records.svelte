<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { MODULES } from '$lib/messages/modules';
	import { may } from '$lib/session.svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { listEntities } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import type { Row } from '$lib/api/daftar';
	import { Button, EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { DataTable, type TableColumn, type TableQuery } from '$lib/components/data';
	import { problemMessage } from '$lib/messages';
	import { guideFor } from '$lib/messages/guides';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import { shopInfo } from './data';
	import { SHOP } from './messages';

	/**
	 * A shop list on the kit's data table (rows are cards on a phone, Jalali
	 * «آخرین تغییر», keyset pages): categories and purchase requests. It reads
	 * the same list API as the generic record list and shows what that API
	 * returns to this user, nothing more; a row opens its generated form.
	 */
	let {
		type,
		title,
		path,
		columns,
		toRow,
		rowLabel,
		empty,
		create
	}: {
		type: string;
		title: string;
		/** The list's own address, without the base: rows open at `<path>/<id>`. */
		path: string;
		columns: TableColumn[];
		toRow: (r: EntityRow, refTitles: Record<string, string>, info: EntityInfo) => Row;
		/** The accessible name of a row's open button. */
		rowLabel: (name: string) => string;
		empty: { title: string; text: string; icon: string };
		/** The «new» action; absent for a list the owner does not add to (requests come from visitors). */
		create?: { label: string; first: string };
	} = $props();

	const readOnly = useReadOnly();

	/** The screen's one-line description is its guide's (#177), so the guide does not repeat it. */
	const intro = $derived(guideFor(path)?.why);
	let info = $state<EntityInfo | null>(null);
	let off = $state(false);
	let failure = $state('');
	let attempt = $state(0);
	let shown: Row[] = [];

	$effect(() => {
		void attempt;
		failure = '';
		shopInfo().then(
			(shop) => {
				info = shop?.[type] ?? null;
				off = !info;
			},
			(e) => (failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});

	const load = $derived.by(() => {
		const def = info;
		return async (tq: TableQuery) => {
			try {
				const res = await listEntities(type, {
					after: tq.after,
					limit: tq.limit,
					...(tq.sort === 'updated_at' ? { sort: 'updated_at' as const, desc: !!tq.desc } : {})
				});
				const rows = def ? res.items.map((r) => toRow(r, res.ref_titles ?? {}, def)) : [];
				shown = rows;
				return { rows, next: res.next };
			} catch (e) {
				throw new Error(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
			}
		};
	});

	const href = (id: string) => `${base}${path}/${encodeURIComponent(id)}`;
	const open = (r: Row) => void goto(href(r.key));

	// A click on a cell opens its row too (Enter does it from the keyboard).
	function onclick(e: MouseEvent) {
		const t = e.target as HTMLElement;
		if (t.closest('button, a, input, select, textarea, label')) return;
		const cell = t.closest<HTMLElement>('td[data-r]');
		const r = cell ? Number(cell.dataset.r) : 0;
		if (r > 0 && shown[r - 1]) open(shown[r - 1]);
	}
</script>

{#if off}
	<PageHeader {title} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader {title} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !info}
	<PageHeader {title} description={intro} />
	<Skeleton lines={6} />
{:else}
	<PageHeader {title} description={intro}>
		{#snippet actions()}
			<Write>{#if create && may(`${type}:write`)}<Button variant="primary" icon="plus" onclick={() => goto(href('new'))}>{create.label}</Button>{/if}</Write>
		{/snippet}
	</PageHeader>

	{#snippet first()}
		<Write><Button variant="primary" icon="plus" onclick={() => goto(href('new'))}>{create?.first}</Button></Write>
	{/snippet}
	{#snippet none()}
		<EmptyState title={empty.title} text={readOnly() ? undefined : empty.text} icon={empty.icon} action={create && may(`${type}:write`) ? first : undefined} />
	{/snippet}

	{#snippet rowAction({ row, name }: { row: Row; name: string })}
		{@const label = readOnly() ? MODULES.view(name) : rowLabel(name)}
		<Button variant="quiet" icon={readOnly() ? 'chevron-end' : 'pencil'} aria-label={label} title={label} onclick={() => open(row)} />
	{/snippet}

	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		<DataTable label={title} {columns} {load} pageSize={25} tools={false} empty={none} {rowAction} rowActionLabel={SHOP.colActions} onrowopen={open} />
	</div>
{/if}

<style>
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
