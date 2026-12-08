<script lang="ts">
	import { Select } from 'bits-ui';
	import Field from './Field.svelte';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';
	import type { Option } from './types';

	/** One choice from a short list (built on Bits UI's select; see ADR 0021). */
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
		onchange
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
		onchange?: (v: string) => void;
	} = $props();

	const selected = $derived(options.find((o) => o.value === value));
</script>

<Field {id} {label} {hint} {error} {required}>
	{#snippet control(c)}
		<Select.Root type="single" bind:value items={options} {disabled} onValueChange={(v) => onchange?.(v)}>
			<Select.Trigger id={c.id} class="kit-input kit-trigger" aria-describedby={c.describedby} aria-invalid={c.invalid || undefined}>
				<span class:placeholder={!selected}>{selected?.label ?? placeholder}</span>
				<Icon name="chevron-down" size={18} />
			</Select.Trigger>
			<Select.Portal>
				<Select.Content class="kit-popup kit-listbox" sideOffset={4}>
					<Select.Viewport>
						{#each options as o (o.value)}
							<Select.Item value={o.value} label={o.label} disabled={o.disabled} class="kit-option">
								{#snippet children({ selected })}
									<span>{o.label}</span>
									{#if selected}<Icon name="check" size={18} />{/if}
								{/snippet}
							</Select.Item>
						{/each}
					</Select.Viewport>
				</Select.Content>
			</Select.Portal>
		</Select.Root>
	{/snippet}
</Field>

<style>
	.placeholder {
		color: var(--kit-color-text-muted);
	}
</style>
