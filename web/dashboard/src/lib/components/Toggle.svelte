<script lang="ts">
	/** An on/off switch (`role="switch"`), for settings that apply at once. */
	let {
		id,
		label,
		checked = $bindable(false),
		disabled = false,
		onchange
	}: { id: string; label: string; checked?: boolean; disabled?: boolean; onchange?: (v: boolean) => void } = $props();

	function flip() {
		checked = !checked;
		onchange?.(checked);
	}
</script>

<div class="toggle">
	<button {id} type="button" role="switch" aria-checked={checked} aria-labelledby="{id}-label" {disabled} onclick={flip}>
		<span class="track" aria-hidden="true"><span class="thumb"></span></span>
	</button>
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<span id="{id}-label" class="label" onclick={() => !disabled && flip()}>{label}</span>
</div>

<style>
	.toggle {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--kit-size-touch);
	}
	button {
		display: grid;
		place-items: center;
		inline-size: var(--kit-size-touch);
		block-size: var(--kit-size-touch);
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
		border-radius: var(--radius-control);
	}
	button:disabled {
		cursor: not-allowed;
		opacity: 0.6;
	}
	button:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 0;
	}
	.track {
		position: relative;
		inline-size: 2.5rem;
		block-size: 1.4rem;
		border-radius: var(--kit-radius-pill);
		background: var(--color-border-default);
		transition: background var(--kit-motion-fast);
	}
	.thumb {
		position: absolute;
		inset-block-start: 0.2rem;
		inset-inline-start: 0.2rem;
		inline-size: 1rem;
		block-size: 1rem;
		border-radius: 50%;
		background: var(--color-surface-raised);
		transition: inset-inline-start var(--kit-motion-fast);
	}
	[aria-checked='true'] .track {
		background: var(--color-surface-inverse);
	}
	[aria-checked='true'] .thumb {
		inset-inline-start: 1.3rem;
		background: var(--color-text-on-inverse);
	}
	.label {
		cursor: pointer;
	}
</style>
