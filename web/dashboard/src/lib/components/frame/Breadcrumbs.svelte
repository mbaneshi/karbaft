<script lang="ts">
	import Icon from '../Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	import type { Crumb } from '../types';
	let { items }: { items: Crumb[] } = $props();
</script>

<!-- One step is the page's own title: it says nothing twice. -->
{#if items.length > 1}
	<nav class="crumbs" aria-label={KIT.breadcrumbs}>
		<ol>
			{#each items as c, i (i)}
				<li>
					{#if i > 0}<span class="sep" aria-hidden="true"><Icon name="chevron-end" size={14} /></span>{/if}
					{#if c.href}<a href={c.href}>{c.label}</a>{:else}<span aria-current="page">{c.label}</span>{/if}
				</li>
			{/each}
		</ol>
	</nav>
{/if}

<style>
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem;
		font-size: var(--font-size-sm);
	}
	li {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}
	.sep {
		color: var(--color-text-muted);
	}
	a {
		color: var(--color-text-muted);
		text-decoration: none;
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 0.25rem;
		border-radius: var(--radius-control);
	}
	a:hover {
		text-decoration: underline;
	}
	a:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	[aria-current='page'] {
		color: var(--color-text-muted);
	}
</style>
