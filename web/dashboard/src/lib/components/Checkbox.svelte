<script lang="ts">
	let {
		id,
		label,
		checked = $bindable(false),
		disabled = false,
		hint
	}: { id: string; label: string; checked?: boolean; disabled?: boolean; hint?: string } = $props();
</script>

<!-- The whole row is the label, so the touch target is the row (44 px high). -->
<label class="check" class:disabled for={id}>
	<input {id} type="checkbox" bind:checked {disabled} aria-describedby={hint ? `${id}-hint` : undefined} />
	<span class="text">
		<span>{label}</span>
		{#if hint}<small id="{id}-hint">{hint}</small>{/if}
	</span>
</label>

<style>
	.check {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: var(--kit-size-touch);
		cursor: pointer;
	}
	.disabled {
		cursor: not-allowed;
		opacity: 0.6;
	}
	input {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		margin: 0;
		accent-color: var(--color-surface-inverse);
		flex: none;
	}
	input:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 3px;
	}
	.text {
		display: flex;
		flex-direction: column;
	}
	small {
		color: var(--kit-color-text-muted);
		font-size: var(--kit-font-size-sm);
	}
</style>
