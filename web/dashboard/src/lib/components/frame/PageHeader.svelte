<script lang="ts">
	import type { Snippet } from 'svelte';

	/** A screen's title, an optional one-line description and its actions (wrap on phones). */
	let { title, description, actions }: { title: string; description?: string; actions?: Snippet } = $props();
</script>

<header class="page-header">
	<div class="text">
		<h1>{title}</h1>
		{#if description}<p>{description}</p>{/if}
	</div>
	{#if actions}<div class="actions">{@render actions()}</div>{/if}
</header>

<style>
	.page-header {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	h1 {
		margin: 0;
		font-size: var(--kit-font-size-xl);
		color: var(--color-text-brand);
	}
	p {
		margin: 0.25rem 0 0;
		color: var(--kit-color-text-muted);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
