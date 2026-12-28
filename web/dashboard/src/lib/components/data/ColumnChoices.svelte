<script lang="ts">
	/**
	 * A ready choice above a list for each column whose values are known: a
	 * referenced title, a yes or no. It sets the list's own filters, so the
	 * table's filter chips and this stay one state.
	 */
	import type { Filter } from '$lib/api/daftar';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import Select from '../Select.svelte';
	import { choicesOf } from './kinds';
	import type { TableColumn } from './table';

	let {
		idPrefix,
		columns,
		filters = $bindable([])
	}: {
		idPrefix: string;
		columns: TableColumn[];
		filters?: Filter[];
	} = $props();

	const choosable = $derived(columns.filter((c) => (choicesOf(c)?.length ?? 0) > 0));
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
		/* One row of equal columns, also on a phone: never two and one. */
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(6rem, 1fr));
		gap: 0 var(--space-gap-inline);
	}
	.choices > :global(*) {
		min-inline-size: 0;
	}
</style>
