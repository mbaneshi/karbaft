<script lang="ts">
	import ChartFrame from './ChartFrame.svelte';
	import { bin, byProvince, provinceName } from './choropleth';
	import { formatValue, type ValueFormat } from './format';
	import { IRAN_VIEWBOX, PROVINCES } from './iranProvinces';
	import { seqColor } from './scale';
	import type { Rank } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * Iran by province, shaded by a ranking keyed by ISO 3166-2 code (Bazdid's
	 * `PlaceRow.province`, e.g. `IR-23`). Five sequential steps of one hue,
	 * light to dark; provinces without data get the neutral "no data" fill.
	 * Rows with an empty or foreign key are not drawn but stay in the table.
	 * The paths are vendored (Natural Earth, public domain; see NOTICE).
	 */
	let {
		title,
		description,
		data,
		format = 'number'
	}: {
		title: string;
		description?: string;
		data: Rank[];
		format?: ValueFormat;
	} = $props();

	const uid = $props.id();
	let active = $state(-1);
	let width = $state(0);
	const fmt = (v: number) => formatValue(v, format);

	const values = $derived(byProvince(data));
	const max = $derived(Math.max(0, ...values.values()));
	/** Provinces with data, largest first: the keyboard and table order. */
	const ranked = $derived(
		[...values.entries()].filter(([, v]) => v > 0).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
	);
	const drawn = $derived(ranked.filter(([k]) => PROVINCES.some((p) => p.code === k)));
	const name = (k: string) => (k ? provinceName(k) : KIT_DATA.unknownPlace);

	const [, , vw, vh] = IRAN_VIEWBOX.split(' ').map(Number);
	const w = $derived(Math.min(width || 480, 560));
	const h = $derived(Math.round((w * vh) / vw));
	const k = $derived(w / vw);
	const activeCode = $derived(active >= 0 ? drawn[active]?.[0] : undefined);

	const steps = $derived(
		[0, 1, 2, 3, 4].map((s) => ({
			color: seqColor(s),
			label: `${fmt(Math.ceil((max * s) / 5))} تا ${fmt(Math.floor((max * (s + 1)) / 5))}`
		}))
	);

	const announce = (i: number) => `${name(drawn[i][0])}: ${fmt(drawn[i][1])}`;
	const tip = (i: number) => {
		const p = PROVINCES.find((q) => q.code === drawn[i][0])!;
		// the map sits at the inline start (right in RTL)
		const left = Math.max(0, (width || w) - w);
		return { x: left + p.cx * k, y: p.cy * k, text: announce(i) };
	};
	function hover(e: PointerEvent) {
		const code = (e.target as Element).getAttribute('data-code');
		active = code ? drawn.findIndex(([c]) => c === code) : -1;
	}
	const top = $derived(ranked.slice(0, 3).map(([c, v]) => `${name(c)} ${fmt(v)}`).join('، '));
</script>

<ChartFrame
	{uid}
	{title}
	{description}
	head={[KIT_DATA.province, title]}
	rows={ranked.map(([c, v]) => [name(c), fmt(v)])}
	count={drawn.length}
	{announce}
	{tip}
	bind:active
	bind:width
>
	{#snippet plot()}
		<svg width={w} height={h} viewBox={IRAN_VIEWBOX} role="img" aria-labelledby="{uid}-t {uid}-d" onpointermove={hover}>
			<title id="{uid}-t">{title}</title>
			<desc id="{uid}-d">{top ? KIT_DATA.mapTop(top) : KIT_DATA.noData}</desc>
			{#each PROVINCES as p (p.code)}
				{@const v = values.get(p.code)}
				{@const s = bin(v, max)}
				<path
					d={p.d}
					class="province"
					class:on={activeCode === p.code}
					data-code={p.code}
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
	.province {
		stroke: var(--color-surface-raised);
		stroke-width: 0.8;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.province.on {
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
