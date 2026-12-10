<script lang="ts">
	import type { Snippet } from 'svelte';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * The shared frame of every chart: title and description, legend, the
	 * data-table fallback toggle, keyboard exploration (arrow keys walk the
	 * marks in reading order, RTL aware; on a time axis, which always runs
	 * left to right, ArrowRight goes forward in time) with a live
	 * announcement, and the hover tooltip. Charts draw only the plot.
	 */
	export interface Tip {
		x: number;
		y: number;
		text: string;
	}

	let {
		uid,
		title,
		description,
		legend = [],
		head,
		rows,
		count,
		announce,
		tip,
		active = $bindable(-1),
		width = $bindable(0),
		timeline = false,
		reach,
		plot
	}: {
		uid: string;
		title: string;
		description?: string;
		legend?: { label: string; color: string }[];
		/** Fallback table: column headings and rows of text. */
		head: string[];
		rows: string[][];
		/** How many marks keyboard exploration walks. */
		count: number;
		announce: (i: number) => string;
		tip?: (i: number) => Tip;
		active?: number;
		width?: number;
		/** The marks are in time order, drawn left to right (oldest left) even in RTL. */
		timeline?: boolean;
		/** Marks the pointer can show a tooltip for, when more than the keyboard walks (a map's empty regions). */
		reach?: number;
		plot: Snippet;
	} = $props();

	let showTable = $state(false);
	const t = $derived(active >= 0 && active < (reach ?? count) && tip ? tip(active) : null);

	function key(e: KeyboardEvent) {
		if (count === 0) return;
		const rtl = !timeline && getComputedStyle(e.currentTarget as Element).direction !== 'ltr';
		const fwd = rtl ? 'ArrowLeft' : 'ArrowRight';
		const back = rtl ? 'ArrowRight' : 'ArrowLeft';
		let next = active;
		if (e.key === fwd || e.key === 'ArrowDown') next = active < 0 ? 0 : Math.min(count - 1, active + 1);
		else if (e.key === back || e.key === 'ArrowUp') next = active < 0 ? 0 : Math.max(0, active - 1);
		else if (e.key === 'Home') next = 0;
		else if (e.key === 'End') next = count - 1;
		else if (e.key === 'Escape') next = -1;
		else return;
		e.preventDefault();
		active = next;
	}
</script>

<figure class="chart" aria-labelledby="{uid}-title">
	<div class="head">
		<div class="text">
			<p class="title" id="{uid}-title">{title}</p>
			{#if description}<p class="desc">{description}</p>{/if}
		</div>
		<button
			type="button"
			class="toggle"
			aria-expanded={showTable}
			aria-controls="{uid}-table"
			onclick={() => (showTable = !showTable)}>{showTable ? KIT_DATA.hideTable : KIT_DATA.showTable}</button
		>
	</div>
	{#if legend.length > 1}
		<ul class="legend" aria-label={KIT_DATA.legend}>
			{#each legend as l (l.label)}
				<li><span class="swatch" style:background={l.color} aria-hidden="true"></span>{l.label}</li>
			{/each}
		</ul>
	{/if}
	<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
	<div
		class="plot"
		role="group"
		aria-label="{title}. {KIT_DATA.explore}"
		aria-describedby="{uid}-live"
		tabindex={count > 0 ? 0 : -1}
		bind:clientWidth={width}
		onkeydown={key}
		onblur={() => (active = -1)}
		onpointerleave={() => (active = -1)}
	>
		{@render plot()}
		{#if t}
			<div
				class="tip"
				aria-hidden="true"
				style:left="{Math.max(8, Math.min(width - 8, t.x))}px"
				style:top="{t.y}px"
			>
				{t.text}
			</div>
		{/if}
	</div>
	<p class="kit-visually-hidden" id="{uid}-live" aria-live="polite">{active >= 0 && active < count ? announce(active) : ''}</p>
	<div id="{uid}-table" class="table-wrap" hidden={!showTable}>
		{#if showTable}
			<table>
				<caption class="kit-visually-hidden">{title}</caption>
				<thead><tr>{#each head as h, i (i)}<th scope="col">{h}</th>{/each}</tr></thead>
				<tbody>
					{#each rows as r, ri (ri)}
						<tr>{#each r as c, ci (ci)}{#if ci === 0}<th scope="row">{c}</th>{:else}<td>{c}</td>{/if}{/each}</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>
</figure>

<style>
	.chart {
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
		color: var(--color-text-default);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.5rem;
	}
	.title {
		margin: 0;
		font-weight: 700;
	}
	.desc {
		margin: 0.15rem 0 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.toggle {
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--color-text-brand);
		font: inherit;
		font-size: var(--font-size-sm);
		cursor: pointer;
	}
	.toggle:hover {
		background: var(--color-surface-hover);
	}
	.toggle:focus-visible,
	.plot:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.legend {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1rem;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--font-size-sm);
	}
	.legend li {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
	}
	.swatch {
		inline-size: 0.75rem;
		block-size: 0.75rem;
		border-radius: calc(var(--radius-control) / 2);
	}
	.plot {
		position: relative;
		min-inline-size: 0;
		border-radius: var(--radius-control);
		touch-action: pan-y;
	}
	.plot :global(svg) {
		display: block;
		overflow: visible;
	}
	.plot :global(text) {
		fill: var(--color-text-muted);
		font-size: var(--font-size-sm);
		font-family: inherit;
	}
	.tip {
		position: absolute;
		transform: translate(-50%, calc(-100% - 10px));
		padding: 0.35rem 0.6rem;
		border-radius: var(--radius-control);
		background: var(--color-surface-inverse);
		color: var(--color-text-on-inverse);
		font-size: var(--font-size-sm);
		white-space: pre-line;
		pointer-events: none;
		box-shadow: var(--shadow-overlay);
		z-index: var(--z-sticky);
		max-inline-size: 16rem;
		inline-size: max-content;
	}
	.table-wrap {
		overflow-x: auto;
	}
	table {
		border-collapse: collapse;
		inline-size: 100%;
		font-size: var(--font-size-sm);
	}
	th,
	td {
		text-align: start;
		padding: 0.4rem 0.6rem;
		border-block-end: 1px solid var(--color-border-default);
	}
	thead th {
		font-weight: 700;
	}
	tbody th {
		font-weight: 400;
	}
</style>
