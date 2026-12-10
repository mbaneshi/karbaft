<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { faPercent, formatValue, type ValueFormat } from './format';
	import { seriesColor } from './scale';
	import type { Rank } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * Shares of a whole. At most six slices: past the fifth, the rest fold
	 * into «سایر» (neutral, never a generated hue). The total sits in the
	 * hole; the legend carries each share, so identity is never colour alone.
	 */
	let {
		title,
		description,
		data,
		format = 'number',
		size = 180
	}: {
		title: string;
		description?: string;
		data: Rank[];
		format?: ValueFormat;
		size?: number;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);
	const fmt = (v: number) => formatValue(v, format);

	const parts = $derived.by(() => {
		const sorted = data.filter((d) => d.value > 0);
		if (sorted.length <= 6) return sorted.map((d, i) => ({ ...d, color: seriesColor(i) }));
		const head = sorted.slice(0, 5).map((d, i) => ({ ...d, color: seriesColor(i) }));
		const rest = sorted.slice(5).reduce((a, d) => a + d.value, 0);
		return [...head, { key: '__other', label: KIT_DATA.other, value: rest, color: 'var(--color-data-other)' }];
	});
	const total = $derived(parts.reduce((a, d) => a + d.value, 0));
	const name = (d: Rank) => d.label ?? d.key;

	const R = $derived(size / 2);
	const r = $derived(size / 2 - Math.max(18, size * 0.16));
	const cx = $derived(R);

	function arc(a0: number, a1: number): string {
		// angles clockwise from 12 o'clock
		const p = (a: number, rad: number) => [cx + rad * Math.sin(a), R - rad * Math.cos(a)].map((n) => n.toFixed(2)).join(' ');
		if (a1 - a0 >= Math.PI * 2 - 1e-6) a1 = a0 + Math.PI * 2 - 1e-4;
		const large = a1 - a0 > Math.PI ? 1 : 0;
		return `M${p(a0, R)}A${R} ${R} 0 ${large} 1 ${p(a1, R)}L${p(a1, r)}A${r} ${r} 0 ${large} 0 ${p(a0, r)}Z`;
	}
	const slices = $derived.by(() => {
		let a = 0;
		return parts.map((d) => {
			const s = { ...d, a0: a, a1: a + (total ? (d.value / total) * Math.PI * 2 : 0) };
			a = s.a1;
			return s;
		});
	});

	const share = (v: number) => (total ? faPercent(v / total) : faPercent(0));
	const announce = (i: number) => `${name(parts[i])}: ${fmt(parts[i].value)} (${share(parts[i].value)})`;
	const tip = (i: number) => {
		const m = (slices[i].a0 + slices[i].a1) / 2;
		const rad = (R + r) / 2;
		// the donut sits at the inline start: the right edge in RTL
		const left = Math.max(0, (width || size) - size);
		return { x: left + cx + rad * Math.sin(m), y: R - rad * Math.cos(m), text: announce(i) };
	};

	function pick(e: PointerEvent) {
		const box = (e.currentTarget as SVGElement).getBoundingClientRect();
		const dx = e.clientX - box.left - cx;
		const dy = e.clientY - box.top - R;
		const d = Math.hypot(dx, dy);
		if (d < r || d > R) return void (active = -1);
		let a = Math.atan2(dx, -dy);
		if (a < 0) a += Math.PI * 2;
		active = slices.findIndex((s) => a >= s.a0 && a < s.a1);
	}
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	head={[KIT_DATA.category, title, KIT_DATA.share]}
	rows={parts.map((d) => [name(d), fmt(d.value), share(d.value)])}
	count={parts.length}
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		<div class="donut">
			<svg width={size} height={size} viewBox="0 0 {size} {size}" role="img" aria-label={title} onpointermove={pick}>
				{#if total === 0}
					<circle cx={cx} cy={R} r={(R + r) / 2} class="empty" stroke-width={R - r} />
				{/if}
				{#each slices as s, i (s.key)}
					<path d={arc(s.a0, s.a1)} style:fill={s.color} class="slice" class:on={active === i} />
				{/each}
				<text x={cx} y={R} dy="-0.2em" text-anchor="middle" class="total">{fmt(total)}</text>
				<text x={cx} y={R} dy="1.2em" text-anchor="middle">{KIT_DATA.total}</text>
			</svg>
			<ul class="parts">
				{#each parts as d, i (d.key)}
					<li class:on={active === i}>
						<span class="swatch" style:background={d.color} aria-hidden="true"></span>
						<span class="name">{name(d)}</span>
						<span class="num">{share(d.value)}</span>
					</li>
				{/each}
			</ul>
		</div>
	{/snippet}
</ChartFrame>

<style>
	.donut {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 1rem 1.5rem;
	}
	.slice {
		stroke: var(--color-surface-raised);
		stroke-width: 2;
	}
	.slice.on {
		stroke: var(--color-text-default);
		stroke-width: 1.5;
	}
	.empty {
		fill: none;
		stroke: var(--color-data-none);
	}
	.total {
		fill: var(--color-text-default);
		font-size: var(--font-size-lg);
		font-weight: 700;
	}
	.parts {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		flex: 0 1 14rem;
		min-inline-size: 9rem;
		font-size: var(--font-size-sm);
	}
	.parts li {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}
	.parts li.on {
		font-weight: 700;
	}
	.swatch {
		inline-size: 0.75rem;
		block-size: 0.75rem;
		border-radius: calc(var(--radius-control) / 2);
		flex: none;
	}
	.name {
		flex: 1;
	}
	.num {
		font-variant-numeric: tabular-nums;
	}
</style>
