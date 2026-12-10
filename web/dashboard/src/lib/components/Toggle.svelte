<script lang="ts">
	import { KIT } from '$lib/messages/kit';

	/**
	 * An on/off switch (`role="switch"`), for settings that apply at once.
	 * It also says (`showState`, on by default) «روشن» / «خاموش» in words and fills the
	 * track with the brand colour when on, so the state never rests on the
	 * knob's side alone (in RTL the knob sits at the inline end, the left,
	 * when on).
	 */
	let {
		id,
		label,
		checked = $bindable(false),
		disabled = false,
		showState = true,
		onchange
	}: {
		id: string;
		label: string;
		checked?: boolean;
		disabled?: boolean;
		showState?: boolean;
		onchange?: (v: boolean) => void;
	} = $props();

	function flip() {
		checked = !checked;
		onchange?.(checked);
	}
</script>

<div class="toggle" class:stated={showState}>
	<button {id} type="button" role="switch" aria-checked={checked} aria-labelledby="{id}-label" {disabled} onclick={flip}>
		<span class="track" aria-hidden="true"><span class="thumb"></span></span>
	</button>
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<span id="{id}-label" class="label" onclick={() => !disabled && flip()}>{label}</span>
	{#if showState}
		<!-- The switch already announces its state; the word is for the eye. -->
		<span class="state" class:on={checked} aria-hidden="true">{checked ? KIT.on : KIT.off}</span>
	{/if}
</div>

<style>
	.toggle {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
	}
	button {
		display: grid;
		place-items: center;
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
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
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 0;
	}
	.track {
		position: relative;
		inline-size: 2.5rem;
		block-size: 1.4rem;
		border-radius: var(--radius-pill);
		background: var(--color-border-default);
		transition: background var(--motion-fast);
	}
	.thumb {
		position: absolute;
		inset-block-start: 0.2rem;
		inset-inline-start: 0.2rem;
		inline-size: 1rem;
		block-size: 1rem;
		border-radius: 50%;
		background: var(--color-surface-raised);
		transition: inset-inline-start var(--motion-fast);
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
	/* The stated switch: an outlined track when off, the brand fill when on. */
	.stated .track {
		background: var(--color-surface-sunken);
		box-shadow: inset 0 0 0 1px var(--color-border-strong);
	}
	.stated .thumb {
		background: var(--color-text-muted);
	}
	.stated [aria-checked='true'] .track {
		background: var(--color-text-brand);
		box-shadow: none;
	}
	.stated [aria-checked='true'] .thumb {
		background: var(--color-surface-raised);
	}
	.state {
		padding: 0 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-pill);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.state.on {
		border-color: var(--color-text-brand);
		color: var(--color-text-brand);
		font-weight: 700;
	}
</style>
