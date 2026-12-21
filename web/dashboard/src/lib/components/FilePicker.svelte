<script lang="ts">
	import Button from './Button.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * Choose one file from the device (#176). The browser's own file control
	 * speaks the browser's language and ignores the theme, so it stays
	 * hidden: a kit button opens it, and the chosen file's name shows beside
	 * the button. The file goes to `onpick` (null when the dialog was left
	 * empty); choosing the same file again fires `onpick` again.
	 */
	let {
		id,
		label,
		accept,
		hint,
		error,
		disabled = false,
		name = $bindable(''),
		onpick
	}: {
		id: string;
		label: string;
		/** The `accept` list of the file input, e.g. `.csv,text/csv`. */
		accept?: string;
		hint?: string;
		error?: string;
		disabled?: boolean;
		/** The chosen file's name; empty until one is chosen. */
		name?: string;
		onpick?: (file: File | null) => void;
	} = $props();

	let input = $state<HTMLInputElement>();
	const describedby = $derived([`${id}-name`, hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' '));

	function change(e: Event & { currentTarget: HTMLInputElement }) {
		const file = e.currentTarget.files?.[0] ?? null;
		e.currentTarget.value = '';
		name = file?.name ?? '';
		onpick?.(file);
	}
</script>

<!-- A group, not a label: the button is the control, named by the field's label and its own text. -->
<div class="kit-file" role="group" aria-labelledby="{id}-l">
	<span class="label" id="{id}-l">{label}</span>
	<input bind:this={input} type="file" {accept} {disabled} class="kit-visually-hidden" tabindex="-1" aria-hidden="true" onchange={change} />
	<div class="row" class:invalid={!!error}>
		<Button {id} icon="file" {disabled} aria-labelledby="{id}-l {id}-b" aria-describedby={describedby} onclick={() => input?.click()}
			><span id="{id}-b">{KIT.chooseFile}</span></Button
		>
		<span class="name" class:none={!name} id="{id}-name">{#if name}<bdi>{name}</bdi>{:else}{KIT.noFile}{/if}</span>
	</div>
	{#if hint}<small id="{id}-hint" class="hint">{hint}</small>{/if}
	{#if error}<p id="{id}-error" class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.kit-file {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		margin-block-end: var(--space-gap-stack);
	}
	.label {
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		padding: 0.25rem;
		border: 1px dashed var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
	}
	.row:hover {
		border-color: var(--color-border-strong);
	}
	.row.invalid {
		border-color: var(--color-state-danger);
	}
	.name {
		min-inline-size: 0;
		overflow-wrap: anywhere;
		padding-inline: 0.25rem;
	}
	.name.none,
	.hint {
		color: var(--color-text-muted);
	}
	.hint,
	.err {
		font-size: var(--font-size-sm);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
