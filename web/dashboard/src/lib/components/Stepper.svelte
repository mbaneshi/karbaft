<script lang="ts">
	import Icon from './Icon.svelte';
	import { faDigits } from './digits';
	import { KIT } from '$lib/messages/kit';

	/**
	 * Where a thing stands on a fixed path of states (an order: new, confirmed,
	 * packed, sent, delivered). It only shows: the actions that move it are the
	 * screen's own buttons. Every step is named in words; the current one is
	 * `aria-current="step"`, a finished one says so to a screen reader, and
	 * colour only repeats both. `stopped` is for a path that was left (a
	 * cancelled order): the word is shown and no step is current. Steps stack
	 * in a narrow container and sit in a row in a wide one.
	 */
	let {
		label,
		steps,
		current,
		stopped
	}: {
		/** The list's accessible name. */
		label: string;
		steps: { id: string; label: string }[];
		/** The id of the step reached; with `stopped`, the last one reached before it. */
		current?: string;
		stopped?: string;
	} = $props();

	const at = $derived(steps.findIndex((s) => s.id === current));
	/** The last step, once reached, is finished rather than under way. */
	const done = (i: number) => i < at || (i === at && (!!stopped || at === steps.length - 1));
</script>

<div class="stepper">
	<ol aria-label={label}>
		{#each steps as s, i (s.id)}
			<li class:done={done(i)} class:current={i === at && !stopped} aria-current={i === at && !stopped ? 'step' : undefined}>
				<span class="mark" aria-hidden="true">
					{#if done(i)}<Icon name="check" size={16} />{:else}{faDigits(i + 1)}{/if}
				</span>
				<span class="name">{s.label}</span>
				{#if done(i)}<span class="kit-visually-hidden">{KIT.stepDone}</span>{/if}
			</li>
		{/each}
	</ol>
	{#if stopped}<p class="left">{stopped}</p>{/if}
</div>

<style>
	.stepper {
		container-type: inline-size;
	}
	ol {
		display: grid;
		gap: 0.35rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
		color: var(--color-text-muted);
	}
	.mark {
		display: grid;
		flex: none;
		place-items: center;
		inline-size: 1.75rem;
		block-size: 1.75rem;
		border: 2px solid var(--color-border-strong);
		border-radius: var(--radius-pill);
		font-size: var(--font-size-sm);
		line-height: 1;
	}
	.done {
		color: var(--color-text-default);
	}
	.done .mark {
		border-color: var(--color-state-success);
		color: var(--color-state-success);
	}
	.current {
		color: var(--color-text-brand);
		font-weight: 700;
	}
	.current .mark {
		border-color: var(--color-text-brand);
		background: var(--color-surface-selected);
	}
	.left {
		margin: var(--space-gap-stack) 0 0;
		padding: 0.25rem 0.75rem;
		border-inline-start: 4px solid var(--color-state-danger);
		color: var(--color-state-danger);
		font-weight: 700;
	}
	@container (min-width: 28rem) {
		ol {
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}
		li {
			flex-direction: column;
			gap: 0.25rem;
			text-align: center;
			font-size: var(--font-size-sm);
		}
	}
</style>
