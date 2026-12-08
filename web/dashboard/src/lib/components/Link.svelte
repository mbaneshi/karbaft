<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAnchorAttributes } from 'svelte/elements';

	let {
		href,
		external = false,
		children,
		...rest
	}: HTMLAnchorAttributes & { href: string; external?: boolean; children?: Snippet } = $props();
</script>

<a {...rest} {href} class="link" rel={external ? 'noopener noreferrer' : rest.rel} target={external ? '_blank' : rest.target}
	>{@render children?.()}</a
>

<style>
	.link {
		color: var(--color-text-brand);
		text-decoration: underline;
		text-underline-offset: 0.2em;
		border-radius: 2px;
	}
	.link:hover {
		text-decoration-thickness: 2px;
	}
	.link:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
