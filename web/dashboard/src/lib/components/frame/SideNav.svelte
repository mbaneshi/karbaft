<script lang="ts">
	import Icon from '../Icon.svelte';
	import { isCurrent, type MenuEntry } from '$lib/menu';

	let {
		items,
		path,
		base,
		label,
		onnavigate
	}: { items: MenuEntry[]; path: string; base: string; label: string; onnavigate?: () => void } = $props();
</script>

<nav class="sidenav" aria-label={label}>
	<ul>
		{#each items as item (item.href)}
			<li>
				<a href="{base}{item.href}" aria-current={isCurrent(item, path) ? 'page' : undefined} onclick={() => onnavigate?.()}>
					{#if item.icon}<Icon name={item.icon} />{/if}
					<span>{item.label}</span>
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	ul {
		list-style: none;
		margin: 0;
		padding: 0.5rem;
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}
	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: var(--kit-size-touch);
		padding-inline: 0.75rem;
		border-radius: var(--radius-control);
		color: var(--color-text-default);
		text-decoration: none;
	}
	a:hover {
		background: var(--kit-color-surface-hover);
	}
	a[aria-current='page'] {
		background: var(--kit-color-surface-selected);
		color: var(--color-text-brand);
		font-weight: 700;
	}
	:global([dir='rtl']) a[aria-current='page'] {
		box-shadow: inset -3px 0 0 var(--color-text-brand);
	}
	:global([dir='ltr']) a[aria-current='page'] {
		box-shadow: inset 3px 0 0 var(--color-text-brand);
	}
	a:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
</style>
