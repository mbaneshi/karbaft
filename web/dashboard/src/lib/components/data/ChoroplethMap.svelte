<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { COMMA } from '$lib/i18n';
	import { bin, byProvince } from './choropleth';
	import { formatValue, type ValueFormat } from './format';
	import { seqColor } from './scale';
	import type { Rank } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * The shared body of the kit's maps (`IranMap`, `WorldMap`): regions
	 * shaded in five sequential steps of one hue, light to dark, against the
	 * largest value; regions without data get the neutral "no data" fill.
	 * Every region shows its name and number on hover (or «بدون داده»); the
	 * keyboard walks the regions with data, largest first. Rows whose key has
	 * no shape are not drawn but stay in the table.
	 */
	export interface Shape {
		code: string;
		d: string;
		cx: number;
		cy: number;
	}

	let {
		title,
		description,
		data,
		format = 'number',
		shapes,
		viewBox,
		name,
		keyLabel,
		maxWidth = 560
	}: {
		title: string;
		description?: string;
		data: Rank[];
		format?: ValueFormat;
		shapes: Shape[];
		viewBox: string;
		/** A region's display name from its key. */
		name: (key: string) => string;
		/** The table's first column heading. */
		keyLabel: string;
		maxWidth?: number;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);
	const fmt = (v: number) => formatValue(v, format);
	const label = (k: string) => (k ? name(k) : KIT_DATA.unknownPlace);

	const values = $derived(byProvince(data));
	const max = $derived(Math.max(0, ...values.values()));
	/** Regions with data, largest first: the keyboard and table order. */
	const ranked = $derived(
		[...values.entries()].filter(([, v]) => v > 0).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
	);
	const byCode = $derived(new Map(shapes.filter((s) => s.code).map((s) => [s.code, s])));
	const drawn = $derived(ranked.filter(([k]) => byCode.has(k)));
	/** Pointer targets: the drawn regions with data first (the keyboard walks these), then the rest. */
	const reach = $derived([
		...drawn.map(([k]) => k),
		...shapes.filter((s) => s.code && !values.get(s.code)).map((s) => s.code)
	]);

	const dims = $derived(viewBox.split(' ').map(Number));
	const vw = $derived(dims[2]);
	const vh = $derived(dims[3]);
	const w = $derived(Math.min(width || 480, maxWidth));
	const h = $derived(Math.round((w * vh) / vw));
	const k = $derived(w / vw);
	const activeCode = $derived(active >= 0 ? reach[active] : undefined);

	const steps = $derived(
		[0, 1, 2, 3, 4].map((s) => ({
			color: seqColor(s),
			label: `${fmt(Math.ceil((max * s) / 5))} تا ${fmt(Math.floor((max * (s + 1)) / 5))}`
		}))
	);

	const say = (code: string) => {
		const v = values.get(code);
		return `${label(code)}: ${v ? fmt(v) : KIT_DATA.noValue}`;
	};
	const announce = (i: number) => say(reach[i]);
	const tip = (i: number) => {
		const p = byCode.get(reach[i])!;
		// the map sits at the inline start (right in RTL)
		const left = Math.max(0, (width || w) - w);
		return { x: left + p.cx * k, y: p.cy * k, text: say(reach[i]) };
	};
	function hover(e: PointerEvent) {
		const code = (e.target as Element).getAttribute('data-code');
		active = code ? reach.indexOf(code) : -1;
	}
	const top = $derived(ranked.slice(0, 3).map(([c, v]) => `${label(c)} ${fmt(v)}`).join(COMMA));
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	head={[keyLabel, title]}
	rows={ranked.map(([c, v]) => [label(c), fmt(v)])}
	count={drawn.length}
	reach={reach.length}
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		<svg width={w} height={h} {viewBox} role="img" aria-label={title} aria-describedby="{uid}-d" onpointermove={hover}>
			<desc id="{uid}-d">{top ? KIT_DATA.mapTop(top) : KIT_DATA.noData}</desc>
			{#each shapes as p, i (p.code || `_${i}`)}
				{@const v = values.get(p.code)}
				{@const s = p.code ? bin(v, max) : -1}
				<path
					d={p.d}
					class="region"
					class:on={!!p.code && activeCode === p.code}
					data-code={p.code || undefined}
					data-step={s}
					style:fill={s < 0 ? 'var(--color-data-none)' : seqColor(s)}
				/>
			{/each}
		</svg>
		{#if max > 0}
			<ul class="scale" aria-label={KIT_DATA.legend}>
				<li><span class="swatch" style:background="var(--color-data-none)"></span>{KIT_DATA.noValue}</li>
				{#each steps as s, i (i)}
					<li><span class="swatch" style:background={s.color}></span>{s.label}</li>
				{/each}
			</ul>
		{/if}
	{/snippet}
</ChartFrame>

<style>
	svg {
		max-inline-size: 100%;
		block-size: auto;
	}
	.region {
		stroke: var(--color-surface-raised);
		stroke-width: 0.8;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.region.on {
		stroke: var(--color-text-default);
		stroke-width: 2;
	}
	.scale {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 0.9rem;
		list-style: none;
		margin: 0.5rem 0 0;
		padding: 0;
		font-size: var(--font-size-sm);
	}
	.scale li {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
	}
	.swatch {
		inline-size: 0.9rem;
		block-size: 0.9rem;
		border-radius: calc(var(--radius-control) / 2);
		border: 1px solid var(--color-border-default);
	}
</style>
