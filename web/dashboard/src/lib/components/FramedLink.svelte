<script lang="ts">
	import type { Snippet } from 'svelte';

	/** A link in a box, beside a page's title: it goes somewhere, as any link, and can be opened in a new tab. */
	let { href, children }: { href: string; children: Snippet } = $props();
</script>

<a class="link" {href}>{@render children()}</a>

<style>
	.link {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		text-decoration: none;
	}
	.link:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
