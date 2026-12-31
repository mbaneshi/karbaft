<script lang="ts">
	import { untrack } from 'svelte';
	import Badge from '../Badge.svelte';
	import { faDigits } from '../digits';
	import Icon from '../Icon.svelte';
	import Tooltip from '../Tooltip.svelte';
	import { currentEntry, groupMenu, type MenuEntry } from '$lib/menu';
	import { guideFor } from '$lib/messages/guides';

	/**
	 * The dashboard menu, flat: one row a section, and under the section of
	 * the current page the names of its screens. Nothing folds: a section's
	 * row goes to its first screen, and Ctrl/⌘K reaches any screen at once.
	 * A section with one screen is that screen's own row. Entries marked
	 * `advanced` come last in their section.
	 * As a `rail` (note 66) every entry shows as an icon, grouped by thin
	 * lines, with its name in a tooltip and as its accessible name.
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
	/** A section's screens in the order they show: the rarely used ones last. */
	const ordered = (all: MenuEntry[]) => [...all.filter((e) => !e.advanced), ...all.filter((e) => e.advanced)];
	/** What waits in a section that shows as one row. */
	const waiting = (all: MenuEntry[]) => all.flatMap((e) => (e.count && e.count.value() > 0 ? [e.count] : []));

	$effect(() => {
		const counts = items.flatMap((i) => (i.count ? [i.count] : []));
		untrack(() => counts.forEach((c) => c.load()));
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

{#snippet screens(all: MenuEntry[])}
	{#each ordered(all) as item (item.href)}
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
{/snippet}

<nav class="sidenav" class:rail aria-label={label}>
	<ul>
		{#each sections as s (s.id)}
			{#if rail}
				<li class="group"><ul aria-label={s.label}>{@render screens(s.items)}</ul></li>
			{:else if s.id === 'home' || s.items.length === 1}
				{@render screens(s.items)}
			{:else if s.id === currentSection}
				<li class="group">
					<span class="head" id="{uid}-{s.id}">{s.label}</span>
					<ul aria-labelledby="{uid}-{s.id}">{@render screens(s.items)}</ul>
				</li>
			{:else}
				{@const first = ordered(s.items)[0]}
				{@const icon = first.icon ?? s.items.find((e) => e.icon)?.icon}
				{@const counts = waiting(s.items)}
				<li>
					<a href="{base}{first.href}" data-section={s.id} onclick={() => onnavigate?.()}>
						{#if icon}<Icon name={icon} />{/if}
						<span>{s.label}</span>
						{#if counts.length}
							<span class="count" aria-hidden="true"><Badge tone="info">{faDigits(counts.reduce((n, c) => n + c.value(), 0))}</Badge></span>
							<span class="kit-visually-hidden">{counts.map((c) => c.label(faDigits(c.value()))).join('، ')}</span>
						{/if}
					</a>
				</li>
			{/if}
		{/each}
	</ul>
</nav>

<style>
	.sidenav {
		padding: 0.25rem 0.5rem 0.5rem;
	}
	/* The open section: its name over its screens, a step in. */
	.head {
		display: block;
		padding: var(--space-gap-inline) 0.75rem 0.25rem;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.group:not(:first-child) {
		margin-block-start: var(--space-gap-inline);
		padding-block-start: 0.25rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	.group:not(:last-child) {
		margin-block-end: var(--space-gap-inline);
		padding-block-end: 0.25rem;
		border-block-end: 1px solid var(--color-border-default);
	}
	.group + .group {
		margin-block-start: 0;
		border-block-start: 0;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.1rem;
	}
	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border-radius: var(--radius-control);
		color: var(--color-text-muted);
		text-decoration: none;
	}
	a:hover {
		background: var(--color-surface-hover);
		color: var(--color-text-default);
	}
	a[aria-current='page'] {
		background: var(--color-surface-selected);
		color: var(--color-text-default);
		font-weight: 600;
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
