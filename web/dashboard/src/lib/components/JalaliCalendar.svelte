<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { COMMA } from '$lib/i18n';
	import Icon from './Icon.svelte';
	import { faDigits } from './digits';
	import { type JDate, WEEKDAYS, column, WEEKDAYS_SHORT, formatJLong, fromIso, monthGrid, monthTitle, toIso, today } from './jalaliCalendar';
	import { KIT } from '$lib/messages/kit';

	/**
	 * A Jalali month grid (in-house; see ADR 0021). Arrow keys follow the
	 * reading direction (in RTL, Arrow Left is the next day), Up/Down move a
	 * week, Home/End the start/end of the week, Page Up/Down a month (with
	 * Shift a year), Enter or Space picks. Values are Gregorian `YYYY-MM-DD`.
	 */
	let {
		value,
		rangeStart,
		rangeEnd,
		min,
		max,
		label,
		onselect
	}: {
		/** The picked day (single mode). */
		value?: string | null;
		/** The picked range (range mode). */
		rangeStart?: string | null;
		rangeEnd?: string | null;
		min?: string;
		max?: string;
		label: string;
		onselect: (iso: string) => void;
	} = $props();

	const now = today();
	// The month shown starts at the picked day and then moves on its own.
	let focused = $state<JDate>(untrack(() => fromIso(value) ?? fromIso(rangeStart) ?? now));
	let grid: HTMLElement | undefined = $state();

	const weeks = $derived(monthGrid(focused.year, focused.month));
	const minD = $derived(fromIso(min));
	const maxD = $derived(fromIso(max));
	const sel = $derived(fromIso(value));
	const rs = $derived(fromIso(rangeStart));
	const re = $derived(fromIso(rangeEnd));

	const disabled = (d: JDate) => (minD != null && d.compare(minD) < 0) || (maxD != null && d.compare(maxD) > 0);
	const same = (a: JDate | null, b: JDate | null) => a != null && b != null && a.compare(b) === 0;
	const inRange = (d: JDate) => rs != null && re != null && d.compare(rs) > 0 && d.compare(re) < 0;
	const isSelected = (d: JDate) => same(d, sel) || same(d, rs) || same(d, re);

	async function move(to: JDate) {
		if (minD && to.compare(minD) < 0) to = minD;
		if (maxD && to.compare(maxD) > 0) to = maxD;
		focused = to;
		await tick();
		grid?.querySelector<HTMLElement>('[data-focused="true"]')?.focus();
	}

	function onkeydown(e: KeyboardEvent) {
		// Computed direction, falling back to the nearest dir attribute (jsdom computes none).
		const css = grid ? getComputedStyle(grid).direction : '';
		const rtl = css ? css === 'rtl' : grid?.closest('[dir]')?.getAttribute('dir') !== 'ltr';
		const fwd = rtl ? 'ArrowLeft' : 'ArrowRight';
		const back = rtl ? 'ArrowRight' : 'ArrowLeft';
		let to: JDate | null = null;
		const col = column(focused);
		switch (e.key) {
			case fwd: to = focused.add({ days: 1 }); break;
			case back: to = focused.subtract({ days: 1 }); break;
			case 'ArrowDown': to = focused.add({ weeks: 1 }); break;
			case 'ArrowUp': to = focused.subtract({ weeks: 1 }); break;
			case 'Home': to = focused.subtract({ days: col }); break;
			case 'End': to = focused.add({ days: 6 - col }); break;
			case 'PageDown': to = focused.add(e.shiftKey ? { years: 1 } : { months: 1 }); break;
			case 'PageUp': to = focused.subtract(e.shiftKey ? { years: 1 } : { months: 1 }); break;
			case 'Enter':
			case ' ':
				e.preventDefault();
				if (!disabled(focused)) onselect(toIso(focused));
				return;
			default:
				return;
		}
		e.preventDefault();
		move(to);
	}

	function shiftMonth(n: number) {
		focused = n > 0 ? focused.add({ months: n }) : focused.subtract({ months: -n });
	}
</script>

<div class="cal">
	<div class="head">
		<button type="button" class="kit-icon-btn" aria-label={KIT.prevMonth} onclick={() => shiftMonth(-1)}><Icon name="chevron-start" /></button>
		<p class="title" aria-live="polite">{monthTitle(focused.year, focused.month)}</p>
		<button type="button" class="kit-icon-btn" aria-label={KIT.nextMonth} onclick={() => shiftMonth(1)}><Icon name="chevron-end" /></button>
	</div>
	<table bind:this={grid} role="grid" aria-label="{label}{COMMA}{monthTitle(focused.year, focused.month)}" {onkeydown}>
		<thead>
			<tr>
				{#each WEEKDAYS_SHORT as w, i (i)}<th scope="col" abbr={WEEKDAYS[i]}>{w}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each weeks as week, wi (wi)}
				<tr>
					{#each week as d, di (di)}
						<td role="gridcell" aria-selected={d ? isSelected(d) : undefined}>
							{#if d}
								<button
									type="button"
									class="day"
									class:today={same(d, now)}
									class:selected={isSelected(d)}
									class:between={inRange(d)}
									data-focused={same(d, focused)}
									data-iso={toIso(d)}
									tabindex={same(d, focused) ? 0 : -1}
									disabled={disabled(d)}
									aria-label={formatJLong(d)}
									aria-current={same(d, now) ? 'date' : undefined}
									onclick={() => {
										focused = d;
										onselect(toIso(d));
									}}>{faDigits(d.day)}</button
								>
							{/if}
						</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.cal {
		inline-size: max-content;
		max-inline-size: 100%;
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.title {
		margin: 0;
		font-weight: 700;
	}
	table {
		border-collapse: collapse;
	}
	th {
		block-size: 2rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
		color: var(--color-text-muted);
	}
	td {
		padding: 0;
		text-align: center;
	}
	.day {
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--color-text-default);
		font: inherit;
		cursor: pointer;
	}
	.day:hover:not(:disabled) {
		background: var(--color-surface-hover);
	}
	.day:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.day:disabled {
		opacity: 0.35;
		cursor: not-allowed;
	}
	.today {
		font-weight: 700;
		box-shadow: inset 0 0 0 1px var(--color-border-default);
	}
	.between {
		background: var(--color-surface-selected);
		border-radius: 0;
	}
	.selected,
	.selected:hover:not(:disabled) {
		background: var(--color-surface-inverse);
		color: var(--color-text-on-inverse);
	}
</style>
