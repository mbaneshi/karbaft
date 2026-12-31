<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import type { Row } from '$lib/api/daftar';
	import Button from '$lib/components/Button.svelte';
	import DataTable from '$lib/components/data/DataTable.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import { MODULES } from '$lib/messages/modules';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';

	/**
	 * The data table of a screen document. A `view-action` it holds whose
	 * address has `{{item.id}}` stands on each row; any other stands under the
	 * words of the empty list.
	 */
	let { actions = [], ...table }: ComponentProps<typeof DataTable> & { actions?: Action[] } = $props();
	const readOnly = useReadOnly();
	const offers = $derived(actions.filter((a) => offered(a, readOnly())));
	/** An action that names no row is the empty list's first button. */
	const shown = $derived(offers.filter((a) => a.href.includes('{{item.id}}')));
	const first = $derived(offers.find((a) => !shown.includes(a)));

	/** A screen that is only read opens a row, it does not edit it. */
	const viewing = (a: Action) => readOnly() && a.icon === 'pencil';
	let rows: Row[] = [];
	const load = $derived.by(() => {
		const from = table.load;
		return async (...args: Parameters<typeof from>) => {
			const page = await from(...args);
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
	{#each shown as a (a)}
		{@const label = viewing(a) ? MODULES.view(name) : a.label.replace('{name}', name)}
		<Button variant="quiet" icon={viewing(a) ? 'chevron-end' : a.icon} aria-label={label} title={label} onclick={() => go(a, row.key)} />
	{/each}
{/snippet}

{#snippet button()}
	{#if first}<Button variant="primary" icon={first.icon} onclick={() => go(first)}>{first.label}</Button>{/if}
{/snippet}

{#snippet none()}
	<EmptyState title={table.emptyTitle ?? ''} text={readOnly() ? undefined : table.emptyText} icon={table.emptyIcon ?? 'table'} action={first ? button : undefined} />
{/snippet}

{#if shown.length}
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		<DataTable {...table} {load} empty={table.emptyTitle ? none : undefined} {rowAction} rowActionLabel={ENTITIES.colActions} onrowopen={(row: Row) => go(shown[0], row.key)} />
	</div>
{:else}
	<DataTable {...table} empty={table.emptyTitle ? none : undefined} />
{/if}

<style>
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
