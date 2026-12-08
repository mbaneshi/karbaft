<script lang="ts">
	import Icon from '../Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	import type { Crumb } from '../types';
	let { items }: { items: Crumb[] } = $props();
</script>

{#if items.length}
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
		font-size: var(--kit-font-size-sm);
	}
	li {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}
	.sep {
		color: var(--kit-color-text-muted);
	}
	a {
		color: var(--color-text-brand);
		text-decoration: none;
		display: inline-flex;
		align-items: center;
		min-block-size: var(--kit-size-touch);
		padding-inline: 0.25rem;
		border-radius: 2px;
	}
	a:hover {
		text-decoration: underline;
	}
	a:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
	}
	[aria-current='page'] {
		color: var(--kit-color-text-muted);
	}
</style>
