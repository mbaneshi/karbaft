<script lang="ts">
	import { untrack } from 'svelte';
	import Badge from '../Badge.svelte';
	import { faDigits } from '../digits';
	import Icon from '../Icon.svelte';
	import Tooltip from '../Tooltip.svelte';
	import { navSections } from './navSections.svelte';
	import { currentEntry, groupMenu, type MenuEntry } from '$lib/menu';
	import { guideFor } from '$lib/messages/guides';
	import { SHELL } from '$lib/messages/shell';

	/**
	 * The dashboard menu in collapsible sections (polish note 26): each
	 * section heading is a disclosure button (`aria-expanded`), the open or
	 * closed state is remembered, and the section holding the current page
	 * opens on navigation. Thin lines separate the sections (note 29).
	 * As a `rail` (note 66) every entry shows as an icon, grouped by the same
	 * dividers, with its name in a tooltip and as its accessible name.
	 * Entries marked `advanced` sit last in their section under a nested
	 * «تنظیمات پیشرفته» disclosure (#366), opened when it holds the current
	 * page; the rail lists them with the rest.
	 * Each entry carries its one-line description (#177), the `why` of its
	 * screen guide: in a tooltip on hover and keyboard focus, and as the
	 * link's accessible description. On touch the same line is the list
	 * page's subtitle or the first line of its guide.
	 */
	let {
		items,
		path,
		base,
		label,
		rail = false,
		tips = true,
		onnavigate
	}: {
		items: MenuEntry[];
		path: string;
		base: string;
		label: string;
		rail?: boolean;
		/** Description tooltips; off in the phone drawer, where nothing hovers. */
		tips?: boolean;
		onnavigate?: () => void;
	} = $props();

	const uid = $props.id();
	const sections = $derived(groupMenu(items));
	const current = $derived(currentEntry(items, path));
	const currentSection = $derived(current ? (current.section ?? 'system') : undefined);
	const foldId = (section: string) => `${section}:advanced`;

	$effect(() => {
		const counts = items.flatMap((i) => (i.count ? [i.count] : []));
		untrack(() => counts.forEach((c) => c.load()));
	});

	$effect(() => {
		const id = currentSection;
		const fold = current?.advanced === true;
		untrack(() => {
			navSections.reveal(id);
			if (fold && id) navSections.reveal(foldId(id));
		});
	});
</script>

{#snippet link(item: MenuEntry, props: Record<string, unknown> = {})}
	{@const about = guideFor(item.href)?.why}
	{@const aboutId = `${uid}-about-${item.href.replace(/[^a-z0-9]+/gi, '-')}`}
	<a
		{...props}
		href="{base}{item.href}"
		aria-current={item.href === current?.href ? 'page' : undefined}
		aria-describedby={about ? aboutId : undefined}
		onclick={() => onnavigate?.()}
	>
		{#if item.icon}<Icon name={item.icon} />{/if}
		<span class:kit-visually-hidden={rail}>{item.label}</span>
		{#if item.count && item.count.value() > 0}
			{@const n = faDigits(item.count.value())}
			<span class="count" aria-hidden="true"><Badge tone="info">{n}</Badge></span>
			<span class="kit-visually-hidden">{item.count.label(n)}</span>
		{/if}
	</a>
	<!-- Outside the link, so the description does not become part of its name. -->
	{#if about}<span id={aboutId} class="kit-visually-hidden">{about}</span>{/if}
{/snippet}

{#snippet described(item: MenuEntry)}
	{@const about = guideFor(item.href)?.why}
	{#if about && tips}
		<Tooltip text={about} side="left">
			{#snippet children(props)}{@render link(item, props)}{/snippet}
		</Tooltip>
	{:else}
		{@render link(item)}
	{/if}
{/snippet}

<nav class="sidenav" class:rail aria-label={label}>
	{#each sections as s (s.id)}
		{@const bare = s.id === 'home'}
		{@const open = rail || bare || navSections.isOpen(s.id)}
		{@const main = rail ? s.items : s.items.filter((e) => !e.advanced)}
		{@const advanced = rail ? [] : s.items.filter((e) => e.advanced)}
		{@const foldOpen = navSections.isOpen(foldId(s.id))}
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
				{#each main as item (item.href)}
					<li>
						{#if rail}
							<!-- The rail sits at the inline start (right in RTL); the tip opens towards the page. -->
							<Tooltip text={item.label} side="left">
								{#snippet children(props)}{@render link(item, props)}{/snippet}
							</Tooltip>
						{:else}
							{@render described(item)}
						{/if}
					</li>
				{/each}
				{#if advanced.length > 0}
					<li>
						<button
							type="button"
							class="head fold"
							aria-expanded={foldOpen}
							aria-controls="{uid}-{s.id}-advanced"
							onclick={() => navSections.toggle(foldId(s.id))}
						>
							<span>{SHELL.advanced}</span>
							<span class="chevron" class:open={foldOpen}><Icon name="chevron-down" size={16} /></span>
						</button>
						<ul id="{uid}-{s.id}-advanced" aria-label={SHELL.advanced} hidden={!foldOpen}>
							{#each advanced as item (item.href)}
								<li>{@render described(item)}</li>
							{/each}
						</ul>
					</li>
				{/if}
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
	.current .head:not(.fold) {
		color: var(--color-text-brand);
	}
	.fold {
		font-weight: 400;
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
	.count {
		margin-inline-start: auto;
	}
	.rail {
		padding-inline: 0.25rem;
	}
	.rail a {
		position: relative;
	}
	.rail .count {
		position: absolute;
		inset-block-start: 0;
		inset-inline-end: 0;
		scale: 0.8;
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
