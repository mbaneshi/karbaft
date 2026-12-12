<script lang="ts">
	import Select from '$lib/components/Select.svelte';
	import { faDigits } from '$lib/components/digits';
	import { MONTHS } from '$lib/components/jalaliCalendar';
	import { jalaliMonthLength, toJalali } from '$lib/jalali';
	import { UI } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';
	import { isoFromParts, partsOf } from './jalaliDate';

	/**
	 * A calendar day (`x-widget: date`) as three Jalali selects: year, month,
	 * day, in Persian digits. The value stays an ISO `YYYY-MM-DD` string; it
	 * is set once all three are chosen, and `''` when empty.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string | null; error?: string } = $props();

	// What is chosen so far; a partial pick is held here until it is whole.
	let y = $state(0);
	let m = $state(0);
	let d = $state(0);
	let last: string | null | undefined;
	$effect.pre(() => {
		if (value === last) return;
		last = value;
		const p = partsOf(value);
		[y, m, d] = p ?? [0, 0, 0];
	});

	function commit() {
		if (!y || !m || !d) return;
		d = Math.min(d, jalaliMonthLength(y, m));
		last = isoFromParts(y, m, d);
		value = last;
	}

	const thisYear = toJalali(new Date().getFullYear(), new Date().getMonth() + 1, new Date().getDate())[0];
	const years = $derived.by(() => {
		const from = Math.min(thisYear - 1, y || thisYear);
		const to = Math.max(thisYear + 3, y || thisYear);
		return Array.from({ length: to - from + 1 }, (_, i) => ({ value: String(from + i), label: faDigits(from + i) }));
	});
	const months = MONTHS.map((name, i) => ({ value: String(i + 1), label: name }));
	const days = $derived(
		Array.from({ length: y && m ? jalaliMonthLength(y, m) : 31 }, (_, i) => ({ value: String(i + 1), label: faDigits(i + 1) }))
	);
	const str = (n: number) => (n ? String(n) : '');
</script>

<fieldset class="jdate" aria-describedby={error ? `${id}-err` : undefined}>
	<legend>{label}</legend>
	<div class="parts">
		<Select id="{id}-d" label={UI.day} options={days} value={str(d)} onchange={(v) => ((d = Number(v)), commit())} />
		<Select id="{id}-m" label={UI.month} options={months} value={str(m)} onchange={(v) => ((m = Number(v)), commit())} />
		<Select id="{id}-y" label={UI.year} options={years} value={str(y)} onchange={(v) => ((y = Number(v)), commit())} />
	</div>
	{#if field['x-hint']}<p class="hint">{field['x-hint']}</p>{/if}
	{#if error}<p class="err" id="{id}-err" role="alert">{error}</p>{/if}
</fieldset>

<style>
	.jdate {
		border: 0;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		font-weight: 600;
		margin-block-end: 0.25rem;
	}
	.parts {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-gap-inline);
	}
	.parts :global(.kit-field) {
		flex: 1 1 6rem;
		min-inline-size: 0;
	}
	.hint,
	.err {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.hint {
		color: var(--color-text-muted);
	}
	.err {
		color: var(--color-state-danger);
	}
</style>
