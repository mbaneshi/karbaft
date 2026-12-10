<script lang="ts">
	import { untrack } from 'svelte';
	import Icon from '../Icon.svelte';
	import Tooltip from '../Tooltip.svelte';
	import { navSections } from './navSections.svelte';
	import { groupMenu, isCurrent, type MenuEntry } from '$lib/menu';

	/**
	 * The dashboard menu in collapsible sections (polish note 26): each
	 * section heading is a disclosure button (`aria-expanded`), the open or
	 * closed state is remembered, and the section holding the current page
	 * opens on navigation. Thin lines separate the sections (note 29).
	 * As a `rail` (note 66) every entry shows as an icon, grouped by the same
	 * dividers, with its name in a tooltip and as its accessible name.
	 */
	let {
		items,
		path,
		base,
		label,
		rail = false,
		onnavigate
	}: { items: MenuEntry[]; path: string; base: string; label: string; rail?: boolean; onnavigate?: () => void } = $props();

	const uid = $props.id();
	const sections = $derived(groupMenu(items));
	const currentSection = $derived.by(() => {
		const entry = items.find((e) => isCurrent(e, path));
		return entry ? (entry.section ?? 'system') : undefined;
	});

	$effect(() => {
		const id = currentSection;
		untrack(() => navSections.reveal(id));
	});
</script>

{#snippet link(item: MenuEntry, props: Record<string, unknown> = {})}
	<a {...props} href="{base}{item.href}" aria-current={isCurrent(item, path) ? 'page' : undefined} onclick={() => onnavigate?.()}>
		{#if item.icon}<Icon name={item.icon} />{/if}
		<span class:kit-visually-hidden={rail}>{item.label}</span>
	</a>
{/snippet}

<nav class="sidenav" class:rail aria-label={label}>
	{#each sections as s (s.id)}
		{@const bare = s.id === 'home'}
		{@const open = rail || bare || navSections.isOpen(s.id)}
		<div class="section" class:current={s.id === currentSection}>
			{#if !rail && !bare}<button
				type="button"
				class="head"
				aria-expanded={open}
				aria-controls="{uid}-{s.id}"
				onclick={() => navSections.toggle(s.id)}
			>
				<span>{s.label}</span>
				<span class="chevron" class:open><Icon name="chevron-down" size={16} /></span>
			</button>{/if}
			<ul id="{uid}-{s.id}" aria-label={bare ? undefined : s.label} hidden={!open}>
				{#each s.items as item (item.href)}
					<li>
						{#if rail}
							<!-- The rail sits at the inline start (right in RTL); the tip opens towards the page. -->
							<Tooltip text={item.label} side="left">
								{#snippet children(props)}{@render link(item, props)}{/snippet}
							</Tooltip>
						{:else}
							{@render link(item)}
						{/if}
					</li>
				{/each}
			</ul>
		</div>
	{/each}
</nav>

<style>
	.sidenav {
		padding: 0.25rem 0.5rem 0.5rem;
	}
	.section + .section {
		border-block-start: 1px solid var(--color-border-default);
	}
	.section {
		padding-block: 0.25rem;
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		inline-size: 100%;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--color-text-muted);
		font: inherit;
		font-size: var(--font-size-sm);
		font-weight: 700;
		text-align: start;
		cursor: pointer;
	}
	.current .head {
		color: var(--color-text-brand);
	}
	.head:hover {
		background: var(--color-surface-hover);
	}
	.head:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.chevron {
		display: inline-grid;
		transition: rotate var(--motion-fast);
	}
	.chevron.open {
		rotate: 180deg;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0 0 0.25rem;
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}
	ul[hidden] {
		display: none;
	}
	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border-radius: var(--radius-control);
		color: var(--color-text-default);
		text-decoration: none;
	}
	a:hover {
		background: var(--color-surface-hover);
	}
	a[aria-current='page'] {
		background: var(--color-surface-selected);
		color: var(--color-text-brand);
		font-weight: 700;
	}
	:global([dir='rtl']) a[aria-current='page'] {
		box-shadow: inset -3px 0 0 var(--color-text-brand);
	}
	:global([dir='ltr']) a[aria-current='page'] {
		box-shadow: inset 3px 0 0 var(--color-text-brand);
	}
	.rail {
		padding-inline: 0.25rem;
	}
	.rail a {
		justify-content: center;
		padding-inline: 0;
	}
	a:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
</style>
