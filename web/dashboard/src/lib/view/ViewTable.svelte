<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import type { Row } from '$lib/api/daftar';
	import Button from '$lib/components/Button.svelte';
	import DataTable from '$lib/components/data/DataTable.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import { MODULES } from '$lib/messages/modules';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';

	/** The data table of a screen document, with the `view-action`s it holds on each row. */
	let { actions = [], ...table }: ComponentProps<typeof DataTable> & { actions?: Action[] } = $props();
	const readOnly = useReadOnly();
	const shown = $derived(actions.filter((a) => offered(a, readOnly())));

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

{#if shown.length}
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		<DataTable {...table} {load} {rowAction} rowActionLabel={ENTITIES.colActions} onrowopen={(row: Row) => go(shown[0], row.key)} />
	</div>
{:else}
	<DataTable {...table} />
{/if}

<style>
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
