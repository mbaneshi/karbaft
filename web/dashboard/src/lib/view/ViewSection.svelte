<script lang="ts">
	import type { Snippet } from 'svelte';
	import { base } from '$app/paths';
	import Link from '$lib/components/Link.svelte';

	/**
	 * A titled part of a screen (#804): a visible heading, an optional link to
	 * the full screen, then the views it holds. The section is a region named
	 * by its heading. `href` is an address under the dashboard, never another
	 * site's.
	 */
	let {
		title,
		href,
		more,
		children
	}: {
		title: string;
		/** The full screen's address under the dashboard, e.g. `/usage`. */
		href?: string;
		/** The link's words; the title when left out. */
		more?: string;
		children?: Snippet;
	} = $props();

	const uid = $props.id();
</script>

<section class="view-section" aria-labelledby="{uid}-title">
	<header class="head">
		<h2 id="{uid}-title">{title}</h2>
		{#if href}<Link href="{base}{href}">{more ?? title}</Link>{/if}
	</header>
	{@render children?.()}
</section>

<style>
	.view-section {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		column-gap: var(--space-gap-stack);
		min-block-size: var(--size-touch);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
		color: var(--color-text-default);
	}
	/* The link is a control of its own, not a word in a sentence: it is as tall as any control. */
	.head :global(a) {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
</style>
