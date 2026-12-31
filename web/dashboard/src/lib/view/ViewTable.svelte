<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import type { Row } from '$lib/api/daftar';
	import Button from '$lib/components/Button.svelte';
	import DataTable from '$lib/components/data/DataTable.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';

	/** The data table of a screen document, with the `view-action`s it holds on each row. */
	let { actions = [], ...table }: ComponentProps<typeof DataTable> & { actions?: Action[] } = $props();
	const readOnly = useReadOnly();
	const shown = $derived(actions.filter((a) => offered(a, readOnly())));
</script>

{#snippet rowAction({ row, name }: { row: Row; name: string })}
	{#each shown as a (a.href)}
		{@const label = a.label.replace('{name}', name)}
		<Button variant="quiet" icon={a.icon} aria-label={label} title={label} onclick={() => go(a, row.key)} />
	{/each}
{/snippet}

{#if shown.length}
	<DataTable {...table} {rowAction} rowActionLabel={ENTITIES.colActions} onrowopen={(row: Row) => go(shown[0], row.key)} />
{:else}
	<DataTable {...table} />
{/if}
