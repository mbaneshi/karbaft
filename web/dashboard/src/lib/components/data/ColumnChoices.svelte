<script lang="ts">
	/**
	 * A ready choice above a list for the first two columns, in the order given,
	 * whose values are known: a referenced title, a yes or no. The others are one
	 * step away, in the list's «add a filter». It sets the list's own filters, so the
	 * table's filter chips and this stay one state.
	 */
	import type { Filter } from '$lib/api/daftar';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import Select from '../Select.svelte';
	import { choicesOf } from './kinds';
	import { opsFor, type TableColumn } from './table';

	let {
		idPrefix,
		columns,
		filters = $bindable([])
	}: {
		idPrefix: string;
		columns: TableColumn[];
		filters?: Filter[];
	} = $props();

	// Two beside the search is what a line holds; which two is the screen's column order.
	const choosable = $derived(columns.filter((c) => (choicesOf(c)?.length ?? 0) > 0 && opsFor(c).includes('eq')).slice(0, 2));
	const chosen = (column: string) => String(filters.find((f) => f.column === column && f.op === 'eq')?.value ?? '');
	function choose(c: TableColumn, value: string) {
		const rest = filters.filter((f) => f.column !== c.key);
		filters = value === '' ? rest : [...rest, { column: c.key, op: 'eq', value: c.show?.as === 'yesno' ? value === 'true' : value }];
	}
</script>

{#if choosable.length}
	<div class="choices">
		{#each choosable as c (c.key)}
			<Select
				id="{idPrefix}by-{c.key.replace('.', '-')}"
				label={c.label}
				options={[{ value: '', label: KIT_DATA.all }, ...choicesOf(c)!]}
				value={chosen(c.key)}
				onchange={(v) => choose(c, v)}
			/>
		{/each}
	</div>
{/if}

<style>
	.choices {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-gap-inline);
	}
	.choices > :global(*) {
		flex: 1 1 9rem;
		max-inline-size: 18rem;
	}
</style>
