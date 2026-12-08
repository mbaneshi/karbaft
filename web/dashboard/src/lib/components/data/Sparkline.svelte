<script lang="ts">
	import { formatValue, type ValueFormat } from './format';
	import { linear, seriesColor } from './scale';
	import './data.css';

	/**
	 * A word-sized trend line, no axes. The first value is at the inline start
	 * (right in RTL); the last value has a dot. Its accessible name says what it
	 * is and where it went: «بازدید: از ۱۲۰ تا ۳۴۰».
	 */
	let {
		values,
		label,
		format = 'number',
		width = 96,
		height = 28,
		series = 0
	}: {
		values: number[];
		/** What the line measures; part of the accessible name. */
		label: string;
		format?: ValueFormat;
		width?: number;
		height?: number;
		/** Categorical slot, 0-based. */
		series?: number;
	} = $props();

	const n = $derived(values.length);
	const y = $derived(linear([Math.min(...values, 0), Math.max(...values, 1)], [height - 3, 3]));
	const x = $derived((i: number) => (n <= 1 ? width / 2 : width - 3 - ((width - 6) * i) / (n - 1)));
	const d = $derived(values.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(''));
	const name = $derived(
		n ? `${label}: از ${formatValue(values[0], format)} تا ${formatValue(values[n - 1], format)}` : label
	);
</script>

<svg class="spark" {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={name}>
	{#if n}
		<path {d} style:stroke={seriesColor(series)} />
		<circle cx={x(n - 1)} cy={y(values[n - 1])} r="2.5" style:fill={seriesColor(series)} />
	{/if}
</svg>

<style>
	.spark {
		display: inline-block;
		vertical-align: middle;
		overflow: visible;
		flex: none;
	}
	path {
		fill: none;
		stroke-width: 1.75;
		stroke-linejoin: round;
		stroke-linecap: round;
	}
</style>
