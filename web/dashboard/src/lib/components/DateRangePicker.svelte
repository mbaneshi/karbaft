<script lang="ts">
	import { Popover } from 'bits-ui';
	import Button from './Button.svelte';
	import Field from './Field.svelte';
	import Icon from './Icon.svelte';
	import JalaliCalendar from './JalaliCalendar.svelte';
	import { formatJ, fromIso } from './jalaliCalendar';
	import { KIT } from '$lib/messages/kit';
	import type { Range } from './types';

	/**
	 * A Jalali day range: the first pick is the start, the second the end
	 * (swapped if earlier). Days are Gregorian `YYYY-MM-DD`, both inclusive.
	 */
	let {
		id,
		label,
		value = $bindable({ start: null, end: null }),
		min,
		max,
		hint,
		error,
		onchange
	}: {
		id: string;
		label: string;
		value?: Range;
		min?: string;
		max?: string;
		hint?: string;
		error?: string;
		onchange?: (r: Range) => void;
	} = $props();

	let open = $state(false);
	let pending = $state<string | null>(null);

	const s = $derived(fromIso(value.start));
	const e = $derived(fromIso(value.end));
	const text = $derived(s && e ? `${KIT.rangeFrom} ${formatJ(s)} ${KIT.rangeTo} ${formatJ(e)}` : KIT.pickRange);

	function pick(iso: string) {
		if (pending == null) {
			pending = iso;
			return;
		}
		const [a, b] = pending <= iso ? [pending, iso] : [iso, pending];
		pending = null;
		value = { start: a, end: b };
		onchange?.(value);
		open = false;
	}
</script>

<Field {id} {label} {hint} {error}>
	{#snippet control(c)}
		<Popover.Root bind:open onOpenChange={(o) => o || (pending = null)}>
			<Popover.Trigger id={c.id} class="kit-input kit-trigger" aria-describedby={c.describedby} aria-invalid={c.invalid || undefined}>
				<span class:muted={!(s && e)}>{text}</span>
				<Icon name="calendar" size={18} />
			</Popover.Trigger>
			<Popover.Portal>
				<Popover.Content class="kit-popup kit-datepop" sideOffset={4} collisionPadding={8} aria-label={label}>
					<JalaliCalendar
						{label}
						rangeStart={pending ?? value.start}
						rangeEnd={pending ? null : value.end}
						{min}
						{max}
						onselect={pick}
					/>
					<p class="kit-range-step" aria-live="polite">{pending ? KIT.rangeTo : KIT.rangeFrom}…</p>
					<div class="kit-datepop-actions">
						<Button
							variant="quiet"
							onclick={() => {
								pending = null;
								value = { start: null, end: null };
								onchange?.(value);
							}}>{KIT.clear}</Button
						>
					</div>
				</Popover.Content>
			</Popover.Portal>
		</Popover.Root>
	{/snippet}
</Field>

<style>
	.muted {
		color: var(--kit-color-text-muted);
	}
	:global(.kit-range-step) {
		margin: 0.25rem 0.5rem 0;
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
	}
</style>
