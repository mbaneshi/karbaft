<script lang="ts">
	import type { Snippet } from 'svelte';

	/** Label, hint and error around one control. `control` receives the ids to wire up. */
	let {
		id,
		label,
		hint,
		error,
		required = false,
		control
	}: {
		id: string;
		label: string;
		hint?: string;
		error?: string;
		required?: boolean;
		control: Snippet<[{ id: string; describedby: string | undefined; invalid: boolean }]>;
	} = $props();

	const describedby = $derived([hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined);
</script>

<div class="kit-field">
	<label for={id} class:req={required}>{label}</label>
	{@render control({ id, describedby, invalid: !!error })}
	{#if hint}<small id="{id}-hint" class="hint">{hint}</small>{/if}
	{#if error}<p id="{id}-error" class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.kit-field {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		margin-block-end: var(--space-gap-stack);
	}
	label {
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	/* The star is for the eye only: the control itself says it is required, and the label stays its plain name. */
	.req::after {
		content: '*';
		content: '*' / '';
		color: var(--color-state-danger);
	}
	.hint {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
	.kit-field :global(.kit-input) {
		font: inherit;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		inline-size: 100%;
	}
	/* Hover, open and disabled look the same on every kit control (#176). */
	.kit-field :global(.kit-input:hover:not(:disabled)) {
		border-color: var(--color-border-strong);
	}
	.kit-field :global(.kit-trigger:hover:not(:disabled)) {
		background: var(--color-surface-hover);
	}
	.kit-field :global(.kit-trigger[data-state='open']) {
		border-color: var(--color-focus-ring);
	}
	.kit-field :global(.kit-input:disabled) {
		background: var(--color-surface-sunken);
		color: var(--color-text-muted);
		cursor: not-allowed;
	}
	.kit-field :global(.kit-input:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 1px;
	}
	.kit-field :global(.kit-input[aria-invalid='true']) {
		border-color: var(--color-state-danger);
	}
</style>
