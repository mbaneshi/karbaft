<script lang="ts">
	import { Combobox } from 'bits-ui';
	import Field from './Field.svelte';
	import Icon from './Icon.svelte';
	import type { Option } from './types';
	import { KIT } from '$lib/messages/kit';

	/** One choice from a long list, filtered as you type (Bits UI combobox). */
	let {
		id,
		label,
		options,
		value = $bindable(''),
		placeholder = KIT.choose,
		hint,
		error,
		required = false,
		disabled = false,
		onsearch
	}: {
		id: string;
		label: string;
		options: Option[];
		value?: string;
		placeholder?: string;
		hint?: string;
		error?: string;
		required?: boolean;
		disabled?: boolean;
		/**
		 * Search elsewhere (e.g. on the server): called with the typed text, and `options` are shown as given.
		 * When the list closes after typing it is called with `''` and `closed` true: the search starts over,
		 * but the user erased nothing.
		 */
		onsearch?: (q: string, closed?: boolean) => void;
	} = $props();

	let search = $state('');
	let open = $state(false);
	const filtered = $derived(
		search === '' || onsearch ? options : options.filter((o) => o.label.toLowerCase().includes(search.trim().toLowerCase()))
	);
	const selectedLabel = $derived(options.find((o) => o.value === value)?.label ?? '');
</script>

<Field {id} {label} {hint} {error} {required}>
	{#snippet control(c)}
		<Combobox.Root
			type="single"
			bind:value
			bind:open
			allowDeselect={!required}
			items={filtered}
			{disabled}
			onOpenChange={(o) => {
				if (!o && search !== '') {
					search = '';
					onsearch?.('', true);
				}
			}}
		>
			<div class="combo">
				<Combobox.Input
					id={c.id}
					class="kit-input"
					{placeholder}
					defaultValue={selectedLabel}
					oninput={(e) => {
						search = e.currentTarget.value;
						onsearch?.(search.trim());
						open = true; // typing (or pasting) always shows the matches
					}}
					aria-describedby={c.describedby}
					aria-invalid={c.invalid || undefined}
				/>
				<Combobox.Trigger class="kit-combo-trigger" aria-label={label}><Icon name="chevron-down" size={18} /></Combobox.Trigger>
			</div>
			<Combobox.Portal>
				<Combobox.Content class="kit-popup kit-listbox" sideOffset={4}>
					{#each filtered as o (o.value)}
						<Combobox.Item value={o.value} label={o.label} disabled={o.disabled} class="kit-option">
							{#snippet children({ selected })}
								<span>{o.label}</span>
								{#if selected}<Icon name="check" size={18} />{/if}
							{/snippet}
						</Combobox.Item>
					{:else}
						<p class="kit-none">{KIT.noMatches}</p>
					{/each}
				</Combobox.Content>
			</Combobox.Portal>
		</Combobox.Root>
	{/snippet}
</Field>

<style>
	.combo {
		position: relative;
		display: flex;
	}
	.combo :global(.kit-input) {
		padding-inline-end: var(--size-touch);
	}
	.combo :global(.kit-combo-trigger) {
		position: absolute;
		inset-inline-end: 0;
		inset-block: 0;
		inline-size: var(--size-touch);
		display: grid;
		place-items: center;
		border: 0;
		background: none;
		color: var(--color-text-default);
		cursor: pointer;
		border-radius: var(--radius-control);
	}
	.combo :global(.kit-combo-trigger:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
</style>
