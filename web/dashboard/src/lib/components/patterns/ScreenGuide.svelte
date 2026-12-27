<script lang="ts">
	import Button from '../Button.svelte';
	import { GUIDE_UI, type ScreenGuideText } from '$lib/messages/guides';

	/**
	 * Why this screen exists, an example, how it links to the others (when it
	 * is part of a family) and three steps. Closed once, it stays closed for
	 * that address. `shown` is the line the page header already shows: the
	 * guide does not repeat it.
	 */
	let { path, text, shown, folded = false }: { path: string; text: ScreenGuideText; shown?: string; folded?: boolean } = $props();

	const key = $derived(`karb.guide.${path}`);
	function seen(k: string): boolean {
		try {
			return localStorage.getItem(k) === '1';
		} catch {
			return false;
		}
	}
	/** The choice made on this mount; `null` until the user chooses. */
	let chosen = $state<{ key: string; open: boolean } | null>(null);
	/** `folded`: the screen is in use, so the guide is one line until it is asked for. Nothing is remembered for that. */
	const open = $derived(chosen?.key === key ? chosen.open : !folded && !seen(key));

	function set(next: boolean) {
		chosen = { key, open: next };
		try {
			if (next) localStorage.removeItem(key);
			else localStorage.setItem(key, '1');
		} catch {
			// Storage blocked: the choice still holds until the page is left.
		}
	}
</script>

{#if open}
	<section class="guide" aria-label={GUIDE_UI.what}>
		{#if text.why !== shown}<p class="why">{text.why}</p>{/if}
		<p class="example"><strong>{GUIDE_UI.example}</strong> <span>{text.example}</span></p>
		{#if text.related}<p class="related">{text.related}</p>{/if}
		<ol>
			{#each text.steps as step (step)}<li>{step}</li>{/each}
		</ol>
		<Button variant="quiet" onclick={() => set(false)}>{GUIDE_UI.gotIt}</Button>
	</section>
{:else}
	<p class="reopen"><Button variant="quiet" icon="info" onclick={() => set(true)}>{GUIDE_UI.what}</Button></p>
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
	.reopen {
		margin: 0;
	}
</style>
