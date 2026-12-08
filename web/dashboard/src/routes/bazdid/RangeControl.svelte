<script lang="ts">
	import { DateRangePicker, Select, Toggle, type Range } from '$lib/components';
	import { today, toIso } from '$lib/components/jalaliCalendar';
	import { BAZDID } from '$lib/messages/bazdid';
	import { PRESETS, presetDays, type BazdidRange, type RangeChoice } from './range';

	/**
	 * The one range control of Bazdid: a preset, a Jalali day range (picking
	 * one makes the range custom) and, where a report has a previous period,
	 * "compare with previous period". Every change goes to `onchange`; the
	 * layout writes it to the URL.
	 */
	let {
		range,
		showCompare = false,
		onchange
	}: { range: BazdidRange; showCompare?: boolean; onchange: (r: BazdidRange) => void } = $props();

	const options = [...PRESETS, 'custom' as const].map((p) => ({ value: p, label: BAZDID.presets[p] }));
	const max = toIso(today());

	function preset(v: string) {
		const choice = v as RangeChoice;
		if (choice === 'custom') return; // the day picker makes a custom range
		onchange({ ...range, choice, ...presetDays(choice, today()) });
	}

	function days(r: Range) {
		if (!r.start || !r.end) return onchange({ ...range, choice: '30d', ...presetDays('30d', today()) });
		onchange({ ...range, choice: 'custom', from: r.start, to: r.end });
	}
</script>

<div class="range" role="group" aria-label={BAZDID.range}>
	<div class="preset">
		<Select id="bazdid-preset" label={BAZDID.range} {options} value={range.choice} onchange={preset} />
	</div>
	<div class="days">
		<DateRangePicker id="bazdid-days" label={BAZDID.rangePicker} value={{ start: range.from, end: range.to }} {max} onchange={days} />
	</div>
	{#if showCompare}
		<div class="compare">
			<Toggle id="bazdid-compare" label={BAZDID.compare} checked={range.compare} onchange={(v) => onchange({ ...range, compare: v })} />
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
		min-block-size: var(--kit-size-touch);
	}
</style>
