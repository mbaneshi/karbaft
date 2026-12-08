<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { axisLabel, formatValue, type ValueFormat } from './format';
	import { barPath, linear, niceTicks, seriesColor, thin } from './scale';
	import type { Rank } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * One measure per category. `horizontal` (the default) is a ranking: bars
	 * grow from the inline start (right in RTL) with their label beside and the
	 * value at the bar's end. `vertical` is for ordered categories such as
	 * days, first at the inline start.
	 */
	let {
		title,
		description,
		data,
		orientation = 'horizontal',
		format = 'number',
		height = 220
	}: {
		title: string;
		description?: string;
		data: Rank[];
		orientation?: 'horizontal' | 'vertical';
		format?: ValueFormat;
		/** Vertical only; horizontal grows with the rows. */
		height?: number;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);
	const w = $derived(width || 640);
	const n = $derived(data.length);
	const fmt = (v: number) => formatValue(v, format);
	const name = (r: Rank) => r.label ?? axisLabel(r.key);
	const max = $derived(Math.max(0, ...data.map((d) => d.value)));

	// horizontal layout
	const ROW = 32;
	const BAR = 18;
	const labelW = $derived(Math.min(160, Math.round(w * 0.34)));
	const valueW = 64;
	const hHeight = $derived(n * ROW + 4);
	const hx = $derived(linear([0, max || 1], [0, Math.max(10, w - labelW - valueW - 8)]));

	// vertical layout
	const PAD = { top: 12, bottom: 28, axis: 52, end: 8 };
	const ticks = $derived(niceTicks(0, max, 4));
	const vy = $derived(linear([0, ticks[ticks.length - 1]], [height - PAD.bottom, PAD.top]));
	const slot = $derived((w - PAD.axis - PAD.end) / Math.max(1, n));
	const bw = $derived(Math.max(2, Math.min(40, slot * 0.68)));
	/** Centre of category i; the first is at the inline start (right). */
	const vx = $derived((i: number) => w - PAD.axis - slot * (i + 0.5));
	const labels = $derived(thin(n, Math.floor((w - PAD.axis) / 64)));

	function pick(e: PointerEvent) {
		const box = (e.currentTarget as SVGElement).getBoundingClientRect();
		if (orientation === 'horizontal') {
			const i = Math.floor((e.clientY - box.top) / ROW);
			active = i >= 0 && i < n ? i : -1;
		} else {
			const i = Math.floor((w - PAD.axis - (e.clientX - box.left)) / slot);
			active = i >= 0 && i < n ? i : -1;
		}
	}

	const announce = (i: number) => `${name(data[i])}: ${fmt(data[i].value)}`;
	const tip = (i: number) =>
		orientation === 'horizontal'
			? { x: w - labelW - hx(data[i].value) / 2, y: i * ROW + 6, text: announce(i) }
			: { x: vx(i), y: vy(data[i].value), text: announce(i) };
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	head={[KIT_DATA.category, title]}
	rows={data.map((d) => [name(d), fmt(d.value)])}
	count={n}
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		{#if orientation === 'horizontal'}
			<svg width={w} height={hHeight} viewBox="0 0 {w} {hHeight}" role="img" aria-labelledby="{uid}-t" onpointermove={pick}>
				<title id="{uid}-t">{title}</title>
				{#each data as d, i (d.key)}
					{@const len = hx(d.value)}
					<g class:on={active === i}>
						<text x={w} y={i * ROW + ROW / 2} dy="0.32em" text-anchor="start" class="label">{name(d)}</text>
						<path d={barPath(w - labelW - len, i * ROW + (ROW - BAR) / 2, len, BAR, 4, 'left')} style:fill={seriesColor(0)} />
						<text x={w - labelW - len - 6} y={i * ROW + ROW / 2} dy="0.32em" text-anchor="start" class="value">{fmt(d.value)}</text>
					</g>
				{/each}
			</svg>
		{:else}
			<svg width={w} {height} viewBox="0 0 {w} {height}" role="img" aria-labelledby="{uid}-t" onpointermove={pick}>
				<title id="{uid}-t">{title}</title>
				{#each ticks as t (t)}
					<line class="grid" x1={PAD.end} x2={w - PAD.axis} y1={vy(t)} y2={vy(t)} />
					<text x={w - PAD.axis + 8} y={vy(t)} dy="0.32em" text-anchor="end">{formatValue(t, 'compact')}</text>
				{/each}
				{#each data as d, i (d.key)}
					<path
						class:on={active === i}
						d={barPath(vx(i) - bw / 2, vy(d.value), bw, vy(0) - vy(d.value), 4, 'top')}
						style:fill={seriesColor(0)}
					/>
					{#if labels.has(i)}<text x={vx(i)} y={height - 8} text-anchor="middle">{name(d)}</text>{/if}
				{/each}
			</svg>
		{/if}
	{/snippet}
</ChartFrame>

<style>
	.grid {
		stroke: var(--color-data-grid);
	}
	.label,
	.value {
		fill: var(--color-text-default);
	}
	path.on,
	.on path {
		stroke: var(--color-text-default);
		stroke-width: 1.5;
	}
</style>
