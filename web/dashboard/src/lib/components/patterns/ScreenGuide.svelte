<script lang="ts">
	import Button from '../Button.svelte';
	import { GUIDE_UI, type ScreenGuideText } from '$lib/messages/guides';

	/**
	 * Why this screen exists, an example, how it links to the others (when it
	 * is part of a family) and three steps. Once read, it is gone for that
	 * address; the lessons stay under «راهنما». `shown` is the line the page header already shows: the
	 * guide does not repeat it.
	 * It starts as one line; «فهمیدم» takes the whole of it away.
	 */
	let { path, text, shown, folded = true }: { path: string; text: ScreenGuideText; shown?: string; folded?: boolean } = $props();

	const key = $derived(`karb.guide.${path}`);
	function seen(k: string): boolean {
		try {
			return localStorage.getItem(k) === '1';
		} catch {
			return false;
		}
	}
	/** The choice made on this mount; `null` until the user chooses. */
	let chosen = $state<{ key: string; to: 'open' | 'gone' } | null>(null);
	const shows = $derived(chosen?.key === key ? chosen.to : seen(key) ? 'gone' : folded ? 'folded' : 'open');

	function got() {
		chosen = { key, to: 'gone' };
		try {
			localStorage.setItem(key, '1');
		} catch {
			// Storage blocked: the choice still holds until the page is left.
		}
		// The button that had the focus is gone: go on from the page's own start.
		document.getElementById('main')?.focus({ preventScroll: true });
	}
</script>

{#if shows === 'open'}
	<section class="guide" aria-label={GUIDE_UI.what}>
		{#if text.why !== shown}<p class="why">{text.why}</p>{/if}
		<p class="example"><strong>{GUIDE_UI.example}</strong> <span>{text.example}</span></p>
		{#if text.related}<p class="related">{text.related}</p>{/if}
		<ol>
			{#each text.steps as step (step)}<li>{step}</li>{/each}
		</ol>
		<Button variant="quiet" onclick={got}>{GUIDE_UI.gotIt}</Button>
	</section>
{:else if shows === 'folded'}
	<p class="ask"><Button variant="quiet" icon="info" onclick={() => (chosen = { key, to: 'open' })}>{GUIDE_UI.what}</Button></p>
{/if}

<style>
	.guide {
		margin-block-end: var(--space-gap-stack);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	p {
		margin: 0 0 var(--space-gap-inline);
	}
	.why {
		font-weight: 700;
	}
	.example {
		color: var(--color-text-muted);
	}
	ol {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline) var(--space-gap-section);
		margin: 0 0 var(--space-gap-inline);
		padding-inline-start: 1.5rem;
	}
	/* Persian digits beside Persian words; Latin digits on the English and Portuguese screens. */
	ol:lang(fa) {
		list-style-type: persian;
	}
	.ask {
		/* the button's own padding stands outside, so its words line up with the title */
		margin: calc(-1 * var(--space-gap-inline)) -1rem var(--space-gap-inline);
	}
</style>
