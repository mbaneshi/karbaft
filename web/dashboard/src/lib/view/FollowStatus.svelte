<script lang="ts">
	import type { Snippet } from 'svelte';

	/**
	 * The head of a screen that follows its read: what is shown and whether it
	 * is being asked again or paused. The screen hands the state in; what it
	 * holds (the number of the moment) stands between the line and the note.
	 */
	let {
		label,
		description,
		following,
		updated,
		on,
		hint,
		off,
		paused,
		children
	}: {
		/** The part's name to a screen reader. */
		label: string;
		description: string;
		following: boolean;
		/** When the last answer came, in words. */
		updated?: string;
		on: string;
		/** A tooltip while following. */
		hint?: string;
		off: string;
		paused: string;
		children?: Snippet;
	} = $props();

	const uid = $props.id();
</script>

<section aria-labelledby="{uid}-label" class="live">
	<h2 id="{uid}-label" class="kit-visually-hidden">{label}</h2>
	<div class="bar">
		<p class="desc">{description}</p>
		<p class="status" data-state={following ? 'on' : 'off'} title={following ? hint : undefined}>
			<span class="dot" aria-hidden="true"></span>
			<span class="word">{following ? on : off}</span>
			{#if updated}<span class="at">{updated}</span>{/if}
		</p>
	</div>
	<div class="now">{@render children?.()}</div>
	{#if !following}<p class="desc" role="status">{paused}</p>{/if}
</section>

<style>
	.live {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem 1rem;
	}
	.now:empty {
		display: none;
	}
	.now {
		max-inline-size: 22rem;
	}
	.desc {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.status {
		margin: 0;
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.word {
		font-weight: 700;
		color: var(--color-text-default);
	}
	.dot {
		position: relative;
		inline-size: 0.6rem;
		block-size: 0.6rem;
		border-radius: 50%;
		background: var(--color-state-success);
	}
	[data-state='off'] .dot {
		background: var(--color-text-muted);
	}
	/* a soft ring that breathes while polling; still under reduced motion */
	[data-state='on'] .dot::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background: var(--color-state-success);
		animation: pulse 2s ease-out infinite;
	}
	@keyframes pulse {
		from {
			transform: scale(1);
			opacity: 0.6;
		}
		to {
			transform: scale(2.6);
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		[data-state='on'] .dot::after {
			animation: none;
			opacity: 0;
		}
	}
</style>
