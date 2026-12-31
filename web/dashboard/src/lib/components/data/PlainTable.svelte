<script lang="ts">
	import { KIT_DATA } from '$lib/messages/kit-data';
	import { formatValue, type ValueFormat } from './format';

	/**
	 * A few rows that have an order of their own (days, stages, steps): all of
	 * them, as given, with no tools. A missing number is said to be unknown,
	 * never zero. On a narrow screen it stays a table: wide ones scroll inside
	 * themselves with the first column kept in place, and are then one tab stop.
	 */
	let {
		label,
		keyLabel,
		measures,
		dimensions = [],
		rows
	}: {
		/** The table's name for assistive technology. */
		label: string;
		/** Heading of the first column. */
		keyLabel: string;
		measures: { key: string; label: string; format?: ValueFormat }[];
		dimensions?: { key: string; label: string }[];
		rows: { key: string; label?: string; values: Record<string, number | null>; text?: Record<string, string> }[];
	} = $props();

	let box = $state<HTMLElement>();
	let width = $state(0);
	const scrolls = $derived(width > 0 && !!rows && !!box && box.scrollWidth > box.clientWidth + 1);
	const say = (v: number | null | undefined, format?: ValueFormat) => (v === null || v === undefined ? KIT_DATA.unknown : formatValue(v, format));
</script>

<!-- A region that scrolls must be reachable by keyboard. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class={["box", { scrolls }]} bind:this={box} bind:clientWidth={width} role={scrolls ? 'region' : undefined} aria-label={scrolls ? label : undefined} tabindex={scrolls ? 0 : undefined}>
	<table aria-label={label}>
		<thead>
			<tr>
				<th scope="col">{keyLabel}</th>
				{#each dimensions as d (d.key)}<th scope="col">{d.label}</th>{/each}
				{#each measures as m (m.key)}<th scope="col">{m.label}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each rows as r (r.key)}
				<tr>
					<th scope="row">{r.label ?? r.key}</th>
					{#each dimensions as d (d.key)}<td>{r.text?.[d.key] ?? ''}</td>{/each}
					{#each measures as m (m.key)}<td class="number">{say(r.values[m.key], m.format)}</td>{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.box {
		overflow-x: auto;
		min-inline-size: 0;
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
	}
	th,
	td {
		padding: 0.35rem 0.6rem;
		text-align: start;
		border-block-end: 1px solid var(--color-border-default);
	}
	thead th {
		color: var(--color-text-muted);
		font-weight: 600;
		white-space: nowrap;
	}
	tbody th {
		font-weight: 400;
	}
	.number {
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}
	/* A shadow at an edge says there is more that way; the cover at each end hides it there. */
	.scrolls {
		background:
			linear-gradient(to right, var(--color-surface-default) 30%, transparent) left / 2.5rem 100% local no-repeat,
			linear-gradient(to left, var(--color-surface-default) 30%, transparent) right / 2.5rem 100% local no-repeat,
			radial-gradient(farthest-side at left, var(--color-border-strong), transparent) left / 0.9rem 100% scroll no-repeat,
			radial-gradient(farthest-side at right, var(--color-border-strong), transparent) right / 0.9rem 100% scroll no-repeat;
	}
	.scrolls:focus-visible {
		outline: 2px solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.scrolls tr > :first-child {
		position: sticky;
		inset-inline-start: 0;
		background: var(--color-surface-default);
		white-space: nowrap;
	}
</style>
