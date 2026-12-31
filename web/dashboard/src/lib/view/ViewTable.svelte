<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import type { Row } from '$lib/api/daftar';
	import Button from '$lib/components/Button.svelte';
	import DataTable from '$lib/components/data/DataTable.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import { MODULES } from '$lib/messages/modules';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Select from '$lib/components/Select.svelte';
	import type { Narrowing } from './reads';
	import SearchBox from '$lib/components/data/SearchBox.svelte';
	import type { ListLoader } from '$lib/components/patterns/types';
	import { KIT } from '$lib/messages/kit';
	import { PATTERNS } from '$lib/messages/patterns';
	import { useReadOnly } from '$lib/readOnly';
	import { addressOf, go, offered, type Action } from './actions';

	/**
	 * The data table of a screen document. A `view-action` it holds whose
	 * address has `{{item.id}}` stands on each row; any other stands under the
	 * words of the empty list.
	 */
	let { actions = [], search, filter, ...table }: ComponentProps<typeof DataTable> & { actions?: Action[]; search?: 'names' | 'all'; filter?: Narrowing } = $props();
	/** The choice stays in the address (`?status=new`, as a message's link writes it). */
	const chosen = $derived.by(() => {
		const v = filter && (page.url?.searchParams.get(filter.field) ?? '');
		return filter?.options.some((o) => o.value === v) ? v! : '';
	});
	function choose(v: string) {
		const url = new URL(page.url);
		if (v) url.searchParams.set(filter!.field, v);
		else url.searchParams.delete(filter!.field);
		void goto(url, { replaceState: true, keepFocus: true, noScroll: true });
	}
	let typed = $state('');
	let q = $state('');
	const id = $props.id();
	const clear = () => (typed = q = '');
	const readOnly = useReadOnly();
	const offers = $derived(actions.filter((a) => offered(a, readOnly())));
	/** A search that found nothing is never «nothing here yet». */
	const empty = $derived(q ? noMatch : chosen ? noneChosen : table.emptyTitle ? none : undefined);
	const asked = $derived(JSON.stringify([q, chosen]));
	/** An action that names no row is the empty list's first button. */
	const shown = $derived(offers.filter((a) => a.href.includes('{{item.id}}')));
	const first = $derived(offers.find((a) => !shown.includes(a)));
	/** A quiet one is the row's own name; the others are buttons at its end. */
	const named = $derived(shown.find((a) => a.look === 'link'));
	const buttons = $derived(shown.filter((a) => a !== named));
	const link = $derived(named && ((row: Row) => addressOf(named, row.key)));

	/** A screen that is only read opens a row, it does not edit it. */
	const viewing = (a: Action) => readOnly() && a.icon === 'pencil';
	let rows: Row[] = [];
	const load = $derived.by(() => {
		const from = chosen ? filter!.load(chosen) : table.load;
		const asked = q;
		return async (query: Parameters<typeof from>[0]) => {
			const page = await (from as ListLoader)(query, asked);
			rows = page.rows;
			return page;
		};
	});

	// A click on a cell opens its row too (Enter does it from the keyboard).
	function onclick(e: MouseEvent) {
		const t = e.target as HTMLElement;
		if (t.closest('button, a, input, select, textarea, label')) return;
		const cell = t.closest<HTMLElement>('td[data-r]');
		const r = cell ? Number(cell.dataset.r) : 0;
		if (r > 0 && rows[r - 1]) go(shown[0], rows[r - 1].key);
	}
</script>

{#snippet rowAction({ row, name }: { row: Row; name: string })}
	{#each buttons as a (a)}
		{@const label = viewing(a) ? MODULES.view(name) : a.label.replace('{name}', name)}
		<Button variant="quiet" icon={viewing(a) ? 'chevron-end' : a.icon} aria-label={label} title={label} onclick={() => go(a, row.key)} />
	{/each}
{/snippet}

{#snippet button()}
	{#if first}<Button variant="primary" icon={first.icon} onclick={() => go(first)}>{first.label}</Button>{/if}
{/snippet}

{#snippet noMatch()}
	<EmptyState title={ENTITIES.noMatch(q)} text={ENTITIES.noMatchText} icon="search">
		{#snippet action()}<Button onclick={clear}>{ENTITIES.clearSearch}</Button>{/snippet}
	</EmptyState>
{/snippet}

{#snippet noneChosen()}
	<EmptyState title={KIT.noneOfChoice} icon="search">
		{#snippet action()}<Button onclick={() => choose('')}>{ENTITIES.showAll}</Button>{/snippet}
	</EmptyState>
{/snippet}

{#snippet none()}
	<EmptyState title={table.emptyTitle ?? ''} text={readOnly() ? undefined : table.emptyText} icon={table.emptyIcon ?? 'table'} action={first ? button : undefined} />
{/snippet}

{#if search}
	<SearchBox {id} label={PATTERNS.searchIn(table.label)} text={ENTITIES.search} hint={search === 'names' ? KIT.searchNames : KIT.searchAll} bind:typed bind:q />
{/if}

{#if filter}
	<Select id="{id}-filter" label={filter.label} options={[{ value: '', label: KIT.allChoices }, ...filter.options]} value={chosen} onchange={choose} />
{/if}

{#if shown.length}
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		<DataTable {...table} {load} {asked} {empty} {link} rowAction={buttons.length ? rowAction : undefined} rowActionLabel={ENTITIES.colActions} onrowopen={(row: Row) => go(shown[0], row.key)} />
	</div>
{:else}
	<DataTable {...table} {load} {asked} {empty} />
{/if}

<style>
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
