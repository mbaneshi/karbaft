<script lang="ts">
	import { formatValue, type ValueFormat } from './format';
	import { spanText } from '$lib/i18n';
	import { linear, seriesColor } from './scale';

	/**
	 * A small trend line. Time runs left to right even in RTL: the first value
	 * is on the left, the last on the right, marked with a dot. `axis` adds a
	 * light baseline at zero and a soft fill, for a sparkline that stands on
	 * its own (a stat card's trend strip). Its accessible name says what it
	 * is and where it went: «بازدید: از ۱۲۰ تا ۳۴۰».
	 */
	let {
		values,
		label,
		format = 'number',
		width = 96,
		height = 28,
		series,
		axis = false
	}: {
		values: number[];
		/** What the line measures; part of the accessible name. */
		label: string;
		format?: ValueFormat;
		width?: number;
		height?: number;
		/** Categorical slot, 0-based; left out, the line stands alone and takes the accent colour. */
		series?: number;
		/** A baseline at zero and a soft fill under the line. */
		axis?: boolean;
	} = $props();

	const color = $derived(series === undefined ? 'var(--color-text-brand)' : seriesColor(series));
	const n = $derived(values.length);
	const PAD = 4;
	const y = $derived(linear([Math.min(...values, 0), Math.max(...values, 1)], [height - (axis ? 1 : 3), PAD]));
	const x = $derived((i: number) => (n <= 1 ? width / 2 : PAD + ((width - 2 * PAD) * i) / (n - 1)));
	const d = $derived(values.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(''));
	const name = $derived(
		n ? `${label}: ${spanText(formatValue(values[0], format), formatValue(values[n - 1], format))}` : label
	);
</script>

<svg class="spark" {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={name}>
	{#if n}
		{#if axis}
			<line class="base" x1="0" x2={width} y1={y(0)} y2={y(0)} />
			{#if n > 1}
				<path class="area" d="{d}L{x(n - 1).toFixed(1)} {y(0).toFixed(1)}L{x(0).toFixed(1)} {y(0).toFixed(1)}Z" style:fill={color} />
			{/if}
		{/if}
		<path class="line" {d} style:stroke={color} />
		<circle class="last" cx={x(n - 1)} cy={y(values[n - 1])} r="3" style:fill={color} />
	{/if}
</svg>

<style>
	.spark {
		display: inline-block;
		vertical-align: middle;
		overflow: visible;
		flex: none;
	}
	.line {
		fill: none;
		stroke-width: 1.75;
		stroke-linejoin: round;
		stroke-linecap: round;
	}
	.area {
		opacity: 0.14;
	}
	.base {
		stroke: var(--color-data-axis);
		stroke-width: 1;
	}
	.last {
		stroke: var(--color-surface-raised);
		stroke-width: 1.5;
	}
</style>
