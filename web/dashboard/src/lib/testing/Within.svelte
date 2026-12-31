<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	/** A route's page inside its own layout, as the router draws them. Without a layout: the page alone. */
	let { layout: Layout, page: Page }: { layout?: Component<{ children: Snippet }>; page: Component } = $props();
</script>

{#if Layout}
	<Layout><Page /></Layout>
{:else}
	<Page />
{/if}
