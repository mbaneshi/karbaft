<script lang="ts">
	import Button from '../Button.svelte';
	import { GUIDE_UI, type ScreenGuideText } from '$lib/messages/guides';

	/** Why this screen exists, an example and three steps. Closed once, it stays closed for that address. */
	let { path, text }: { path: string; text: ScreenGuideText } = $props();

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
	const open = $derived(chosen?.key === key ? chosen.open : !seen(key));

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
		<p class="why">{text.why}</p>
		<p class="example"><strong>{GUIDE_UI.example}</strong> <span>{text.example}</span></p>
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
	.reopen {
		margin: 0;
	}
</style>
