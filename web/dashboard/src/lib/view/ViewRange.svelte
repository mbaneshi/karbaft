<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { DateRangePicker, Select, Toggle, type Range } from '$lib/components';
	import { today, toIso } from '$lib/components/jalaliCalendar';
	import { BAZDID } from '$lib/messages/bazdid';
	import { PRESETS, presetDays, readRange, writeRange, type BazdidRange, type RangeChoice } from '../../routes/bazdid/range';

	/**
	 * A screen's one date range: a preset, a Jalali day range (picking one
	 * makes the range custom) and, with `compare`, "compare with previous
	 * period". It reads the address and writes its change back to it, so
	 * every screen of the area and a copied link share the range.
	 */
	let { label, compare = false }: { label: string; compare?: boolean } = $props();

	const range = $derived(readRange(page.url.searchParams));
	const options = [...PRESETS, 'custom' as const].map((p) => ({ value: p, label: BAZDID.presets[p] }));
	const max = toIso(today());

	function change(r: BazdidRange) {
		void goto(`${page.url.pathname.replace(/\/$/, '')}${writeRange(r)}`, { replaceState: true, keepFocus: true, noScroll: true });
	}

	function preset(v: string) {
		const choice = v as RangeChoice;
		if (choice === 'custom') return; // the day picker makes a custom range
		change({ ...range, choice, ...presetDays(choice, today()) });
	}

	function days(r: Range) {
		if (!r.start || !r.end) return change({ ...range, choice: '30d', ...presetDays('30d', today()) });
		change({ ...range, choice: 'custom', from: r.start, to: r.end });
	}
</script>

<div class="range" role="group" aria-label={label}>
	<div class="preset">
		<Select id="bazdid-preset" {label} {options} value={range.choice} onchange={preset} />
	</div>
	<div class="days">
		<DateRangePicker id="bazdid-days" label={BAZDID.rangePicker} value={{ start: range.from, end: range.to }} {max} onchange={days} />
	</div>
	{#if compare}
		<div class="compare">
			<Toggle id="bazdid-compare" label={BAZDID.compare} checked={range.compare} onchange={(v) => change({ ...range, compare: v })} />
		</div>
	{/if}
</div>

<style>
	.range {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--space-gap-stack) var(--space-gap-inline);
	}
	.preset {
		flex: 0 1 12rem;
		min-inline-size: 10rem;
	}
	.days {
		flex: 1 1 16rem;
		max-inline-size: 22rem;
	}
	.compare {
		display: flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
</style>
