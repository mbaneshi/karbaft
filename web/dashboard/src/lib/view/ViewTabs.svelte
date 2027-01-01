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
		query = '',
		look = 'tabs'
	}: {
		/** What the row is called to a screen reader. */
		label: string;
		links: { label: string; to: string }[];
		/** The screen that is open. */
		current?: string;
		query?: string;
		/** As tabs over a line, or as buttons with the open one filled; links either way. */
		look?: 'tabs' | 'buttons';
	} = $props();
</script>

<nav class="sections" class:buttons={look === 'buttons'} aria-label={label}>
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
	.buttons ul {
		gap: var(--space-gap-inline);
		border: 0;
	}
	.buttons a {
		padding-inline: 1rem;
		font-weight: 400;
		color: var(--color-text-brand);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
	}
	.buttons a:hover {
		color: var(--color-text-brand);
	}
	.buttons a:focus-visible {
		outline-offset: -2px;
	}
	.buttons a[aria-current='page'] {
		color: var(--color-text-on-inverse);
		font-weight: 400;
		background: var(--color-surface-inverse);
		border-color: transparent;
	}
</style>
