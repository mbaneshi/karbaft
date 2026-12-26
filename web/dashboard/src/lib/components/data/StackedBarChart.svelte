<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { COMMA } from '$lib/i18n';
	import { axisLabel, formatValue, type ValueFormat } from './format';
	import { barPath, linear, niceTicks, seriesColor, thin } from './scale';
	import type { StackSeries } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * Parts of a whole per category (e.g. visits per day by device). Up to
	 * six series stack from the baseline in legend order, with a 2 px surface
	 * gap between segments; only the top segment has a rounded end.
	 */
	let {
		title,
		description,
		categories,
		series,
		format = 'number',
		height = 240
	}: {
		title: string;
		description?: string;
		/** Category keys; days (`YYYY-MM-DD`) are shown in Jalali. */
		categories: string[];
		series: StackSeries[];
		format?: ValueFormat;
		height?: number;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);
	const w = $derived(width || 640);
	const n = $derived(categories.length);
	const shown = $derived(series.slice(0, 6));
	const fmt = (v: number) => formatValue(v, format);
	const totals = $derived(categories.map((_, i) => shown.reduce((a, s) => a + Math.max(0, s.values[i] ?? 0), 0)));

	const PAD = { top: 12, bottom: 28, axis: 52, end: 8 };
	const ticks = $derived(niceTicks(0, Math.max(0, ...totals), 4));
	const y = $derived(linear([0, ticks[ticks.length - 1]], [height - PAD.bottom, PAD.top]));
	const slot = $derived((w - PAD.axis - PAD.end) / Math.max(1, n));
	const bw = $derived(Math.max(2, Math.min(40, slot * 0.68)));
	/** Centre of category i: time runs left to right even in RTL. */
	const cx = $derived((i: number) => PAD.end + slot * (i + 0.5));
	const labels = $derived(thin(n, Math.floor((w - PAD.axis) / 64)));

	/** Segments of category i, bottom up, with a 2 px gap between them. */
	function segments(i: number) {
		let acc = 0;
		const out: { si: number; y: number; h: number; top: boolean }[] = [];
		const last = shown.map((s) => (s.values[i] ?? 0) > 0).lastIndexOf(true);
		shown.forEach((s, si) => {
			const v = Math.max(0, s.values[i] ?? 0);
			if (!v) return;
			const yTop = y(acc + v);
			const yBot = y(acc) - (acc > 0 ? 2 : 0);
			acc += v;
			out.push({ si, y: yTop, h: yBot - yTop, top: si === last });
		});
		return out;
	}

	function pick(e: PointerEvent) {
		const box = (e.currentTarget as SVGElement).getBoundingClientRect();
		const i = Math.floor((e.clientX - box.left - PAD.end) / slot);
		active = i >= 0 && i < n ? i : -1;
	}

	const announce = (i: number) =>
		`${axisLabel(categories[i])}: ${shown.map((s) => `${s.label} ${fmt(s.values[i] ?? 0)}`).join(COMMA)}${COMMA}${KIT_DATA.total} ${fmt(totals[i])}`;
	const tip = (i: number) => ({
		x: cx(i),
		y: y(totals[i]),
		text: [
			axisLabel(categories[i]),
			...shown.map((s) => `${s.label}: ${fmt(s.values[i] ?? 0)}`),
			`${KIT_DATA.total}: ${fmt(totals[i])}`
		].join('\n')
	});
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	legend={shown.map((s, i) => ({ label: s.label, color: seriesColor(i) }))}
	head={[KIT_DATA.category, ...shown.map((s) => s.label), KIT_DATA.total]}
	rows={categories.map((c, i) => [axisLabel(c), ...shown.map((s) => fmt(s.values[i] ?? 0)), fmt(totals[i])])}
	count={n}
	timeline
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		<svg width={w} {height} viewBox="0 0 {w} {height}" role="img" aria-label={title} onpointermove={pick}>
			{#each ticks as t (t)}
				<line class="grid" x1={PAD.end} x2={w - PAD.axis} y1={y(t)} y2={y(t)} />
				<text x={w - PAD.axis + 8} y={y(t)} dy="0.32em" text-anchor="end">{formatValue(t, 'compact')}</text>
			{/each}
			{#each categories as c, i (c)}
				<g class:on={active === i}>
					{#each segments(i) as g (g.si)}
						<path
							d={g.top ? barPath(cx(i) - bw / 2, g.y, bw, g.h, 4, 'top') : `M${cx(i) - bw / 2} ${g.y}h${bw}v${g.h}h${-bw}Z`}
							style:fill={seriesColor(g.si)}
						/>
					{/each}
				</g>
				{#if labels.has(i)}<text x={cx(i)} y={height - 8} text-anchor="middle">{axisLabel(c)}</text>{/if}
			{/each}
		</svg>
	{/snippet}
</ChartFrame>

<style>
	.grid {
		stroke: var(--color-data-grid);
	}
	.on path {
		stroke: var(--color-text-default);
		stroke-width: 1.5;
	}
</style>
