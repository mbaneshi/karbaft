<script lang="ts">
	import { base } from '$app/paths';
	import { address } from '$lib/screens/addresses';

	/**
	 * The screens of one area as a row of links, the current one marked. A link
	 * names a screen, never an address; `query` is carried to every link, so a
	 * chosen range stays.
	 */
	let {
		label,
		links,
		current,
		query = ''
	}: {
		/** What the row is called to a screen reader. */
		label: string;
		links: { label: string; to: string }[];
		/** The screen that is open. */
		current?: string;
		query?: string;
	} = $props();
</script>

<nav class="sections" aria-label={label}>
	<ul>
		{#each links as item (item.to)}
			<li><a href="{base}{address(item.to)}{query}" aria-current={current === item.to ? 'page' : undefined}>{item.label}</a></li>
		{/each}
	</ul>
</nav>

<style>
	.sections ul {
		display: flex;
		gap: 0.25rem;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		list-style: none;
		overflow-x: auto;
		border-block-end: 1px solid var(--color-border-default);
	}
	.sections a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		color: var(--color-text-muted);
		text-decoration: none;
		white-space: nowrap;
		border-block-end: 2px solid transparent;
		border-start-start-radius: var(--radius-control);
		border-start-end-radius: var(--radius-control);
	}
	.sections a:hover {
		background: var(--color-surface-hover);
		color: var(--color-text-default);
	}
	.sections a:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -2px;
	}
	.sections a[aria-current='page'] {
		color: var(--color-text-brand);
		font-weight: 700;
		border-block-end-color: var(--color-accent-edge);
	}
</style>
