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
	<label for={id}>{label}{#if required}<span aria-hidden="true" class="req"> *</span>{/if}</label>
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
		font-size: var(--kit-font-size-sm);
		font-weight: 600;
	}
	.req {
		color: var(--color-state-danger);
	}
	.hint {
		color: var(--kit-color-text-muted);
		font-size: var(--kit-font-size-sm);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--kit-font-size-sm);
	}
	.kit-field :global(.kit-input) {
		font: inherit;
		min-block-size: var(--kit-size-touch);
		padding-inline: 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		inline-size: 100%;
	}
	.kit-field :global(.kit-input:focus-visible) {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 1px;
	}
	.kit-field :global(.kit-input[aria-invalid='true']) {
		border-color: var(--color-state-danger);
	}
</style>
