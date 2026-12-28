<script lang="ts">
	import DatePicker from '$lib/components/DatePicker.svelte';
	import Select from '$lib/components/Select.svelte';
	import { UI, timeIn } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';
	import { type Local, knownTz, nowLocal, toLocal, toUtc, two } from './datetime';

	/**
	 * A moment in time (`x-widget: datetime`): a Jalali day on the kit's date
	 * picker plus hour and minute, in the site's timezone (`x-timezone`). The
	 * value stays a UTC ISO string; empty is `''` (the field is left out).
	 */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string | null; error?: string; required?: boolean } = $props();

	const tz = $derived(knownTz(field['x-timezone']));
	const local = $derived(toLocal(value, tz));
	const zone = $derived(tz === 'Asia/Tehran' ? UI.timeInIran : timeIn(tz));
	// Hour and minute wait for a day (#176): say so, instead of two silent disabled selects.
	const hint = $derived(local ? zone : `${zone}. ${UI.dayFirst}`);

	const HOURS = Array.from({ length: 24 }, (_, h) => ({ value: String(h), label: two(h) }));
	// Five-minute steps, plus the stored minute when it falls between them.
	const minutes = $derived(
		Array.from({ length: 12 }, (_, i) => i * 5)
			.concat(local && local.minute % 5 ? [local.minute] : [])
			.sort((a, b) => a - b)
			.map((m) => ({ value: String(m), label: two(m) }))
	);

	function set(next: Partial<Local>) {
		const base = local ?? nowLocal(tz);
		value = toUtc({ ...base, ...next }, tz);
	}
	function pickDay(day: string | null) {
		if (day === null) value = '';
		else set({ day });
	}
</script>

<div class="datetime">
	<div class="day">
		<DatePicker {id} {label} {required} {hint} {error} bind:value={() => local?.day ?? null, pickDay} />
	</div>
	<div class="time">
		<Select
			id="{id}-h"
			label={UI.hour}
			options={HOURS}
			value={local ? String(local.hour) : ''}
			placeholder="--"
			disabled={!local}
			onchange={(v) => set({ hour: Number(v) })}
		/>
		<span class="colon" aria-hidden="true">:</span>
		<Select
			id="{id}-m"
			label={UI.minute}
			options={minutes}
			value={local ? String(local.minute) : ''}
			placeholder="--"
			disabled={!local}
			onchange={(v) => set({ minute: Number(v) })}
		/>
	</div>
</div>

<style>
	.datetime {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		gap: 0 var(--space-gap-inline);
	}
	.day {
		flex: 1 1 14rem;
		min-inline-size: 0;
	}
	/* Hour on the left of the minute, as a clock reads, in the RTL page. */
	.time {
		display: flex;
		flex-direction: row-reverse;
		align-items: flex-start;
		gap: 0.25rem;
	}
	.time :global(.kit-field) {
		inline-size: 5.5rem;
	}
	.colon {
		align-self: center;
		padding-block-start: 0.5rem;
		font-weight: 700;
	}
</style>
