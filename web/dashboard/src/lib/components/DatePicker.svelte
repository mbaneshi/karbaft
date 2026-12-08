<script lang="ts">
	import { Popover } from 'bits-ui';
	import Button from './Button.svelte';
	import Field from './Field.svelte';
	import Icon from './Icon.svelte';
	import JalaliCalendar from './JalaliCalendar.svelte';
	import { formatJ, fromIso, toIso, today } from './jalaliCalendar';
	import { KIT } from '$lib/messages/kit';

	/** One Jalali day. `value` is a Gregorian `YYYY-MM-DD` (or null), as the API speaks. */
	let {
		id,
		label,
		value = $bindable(null),
		min,
		max,
		hint,
		error,
		required = false
	}: {
		id: string;
		label: string;
		value?: string | null;
		min?: string;
		max?: string;
		hint?: string;
		error?: string;
		required?: boolean;
	} = $props();

	let open = $state(false);
	const shown = $derived(fromIso(value));

	function pick(iso: string | null) {
		value = iso;
		open = false;
	}
</script>

<Field {id} {label} {hint} {error} {required}>
	{#snippet control(c)}
		<Popover.Root bind:open>
			<Popover.Trigger id={c.id} class="kit-input kit-trigger" aria-describedby={c.describedby} aria-invalid={c.invalid || undefined}>
				<span class:muted={!shown}>{shown ? formatJ(shown) : KIT.pickDate}</span>
				<Icon name="calendar" size={18} />
			</Popover.Trigger>
			<Popover.Portal>
				<Popover.Content class="kit-popup kit-datepop" sideOffset={4} collisionPadding={8} aria-label={label}>
					<JalaliCalendar {label} {value} {min} {max} onselect={pick} />
					<div class="kit-datepop-actions">
						<Button variant="quiet" onclick={() => pick(toIso(today()))}>{KIT.today}</Button>
						{#if !required}<Button variant="quiet" onclick={() => pick(null)}>{KIT.clear}</Button>{/if}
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
	:global(.kit-datepop) {
		max-block-size: none;
		padding: 0.5rem;
	}
	:global(.kit-datepop-actions) {
		display: flex;
		justify-content: space-between;
		border-block-start: 1px solid var(--color-border-default);
		padding-block-start: 0.25rem;
		margin-block-start: 0.25rem;
	}
</style>
