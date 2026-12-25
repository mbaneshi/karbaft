<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { COMMA, spanText } from '$lib/i18n';
	import { axisLabel, formatValue, type ValueFormat } from './format';
	import { linear, niceTicks, seriesColor, thin } from './scale';
	import type { Series } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * Values over time (or ordered categories), one to six series. Time runs
	 * left to right even in RTL (oldest left, newest right); the value axis
	 * sits on the right, beside the newest values. Hand-written SVG; colours
	 * from `--color-data-series-*` only.
	 */
	let {
		title,
		description,
		series,
		format = 'number',
		height = 220,
		area = false
	}: {
		title: string;
		description?: string;
		series: Series[];
		format?: ValueFormat;
		height?: number;
		/** Fill under a single series. */
		area?: boolean;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);

	const shown = $derived(series.slice(0, 6));
	const xs = $derived(shown[0]?.points.map((p) => p.x) ?? []);
	const n = $derived(xs.length);
	const w = $derived(width || 640);
	const PAD = { top: 12, bottom: 28, axis: 52, end: 12 };
	const ticks = $derived(niceTicks(0, Math.max(0, ...shown.flatMap((s) => s.points.map((p) => p.y))), 4));
	const y = $derived(linear([ticks[0], ticks[ticks.length - 1]], [height - PAD.bottom, PAD.top]));
	// Time runs left (first) to right (last); the value axis is on the right.
	const x0 = $derived(PAD.end);
	const x1 = $derived(w - PAD.axis);
	const x = $derived((i: number) => (n <= 1 ? (x0 + x1) / 2 : x0 + ((x1 - x0) * i) / (n - 1)));
	const labels = $derived(thin(n, Math.floor((x1 - x0) / 72)));

	function path(s: Series): string {
		return s.points.map((p, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(p.y).toFixed(1)}`).join('');
	}
	const fmt = (v: number) => formatValue(v, format);

	function nearest(e: PointerEvent) {
		if (n === 0) return;
		const box = (e.currentTarget as SVGElement).getBoundingClientRect();
		const px = e.clientX - box.left;
		const t = n <= 1 ? 0 : Math.round(((px - x0) / (x1 - x0)) * (n - 1));
		active = Math.max(0, Math.min(n - 1, t));
	}

	const head = $derived([KIT_DATA.day, ...shown.map((s) => s.label)]);
	const rows = $derived(xs.map((d, i) => [axisLabel(d), ...shown.map((s) => fmt(s.points[i]?.y ?? 0))]));
	const announce = (i: number) =>
		`${axisLabel(xs[i])}: ${shown.map((s) => `${s.label} ${fmt(s.points[i]?.y ?? 0)}`).join(COMMA)}`;
	const tip = (i: number) => ({
		x: x(i),
		y: Math.min(...shown.map((s) => y(s.points[i]?.y ?? 0))),
		text: [axisLabel(xs[i]), ...shown.map((s) => `${s.label}: ${fmt(s.points[i]?.y ?? 0)}`)].join('\n')
	});
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	legend={shown.map((s, i) => ({ label: s.label, color: seriesColor(i) }))}
	{head}
	{rows}
	count={n}
	timeline
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		<svg
			width={w}
			{height}
			viewBox="0 0 {w} {height}"
			role="img"
			aria-label={title} aria-describedby="{uid}-d"
			onpointermove={nearest}
		>
			<desc id="{uid}-d">{n ? spanText(axisLabel(xs[0]), axisLabel(xs[n - 1])) : ''}</desc>
			{#each ticks as t (t)}
				<line class="grid" x1={x0} x2={x1} y1={y(t)} y2={y(t)} />
				<text x={x1 + 8} y={y(t)} dy="0.32em" text-anchor="end">{formatValue(t, 'compact')}</text>
			{/each}
			{#each xs as d, i (d)}
				{#if labels.has(i)}<text x={x(i)} y={height - 8} text-anchor="middle">{axisLabel(d)}</text>{/if}
			{/each}
			{#if area && shown.length === 1 && n > 1}
				<path
					class="area"
					d="{path(shown[0])}L{x(n - 1)} {y(ticks[0])}L{x(0)} {y(ticks[0])}Z"
					style:fill={seriesColor(0)}
				/>
			{/if}
			{#each shown as s, si (s.id)}
				<path class="line" d={path(s)} style:stroke={seriesColor(si)} />
			{/each}
			{#if active >= 0 && active < n}
				<line class="cross" x1={x(active)} x2={x(active)} y1={PAD.top} y2={height - PAD.bottom} />
				{#each shown as s, si (s.id)}
					<circle class="dot" cx={x(active)} cy={y(s.points[active]?.y ?? 0)} r="4.5" style:fill={seriesColor(si)} />
				{/each}
			{/if}
		</svg>
	{/snippet}
</ChartFrame>

<style>
	.grid {
		stroke: var(--color-data-grid);
		stroke-width: 1;
	}
	.line {
		fill: none;
		stroke-width: 2;
		stroke-linejoin: round;
		stroke-linecap: round;
	}
	.area {
		opacity: 0.14;
	}
	.cross {
		stroke: var(--color-data-axis);
		stroke-width: 1;
	}
	.dot {
		stroke: var(--color-surface-raised);
		stroke-width: 2;
	}
</style>
