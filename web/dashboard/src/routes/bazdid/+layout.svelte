<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { PageHeader } from '$lib/components';
	import { BAZDID } from '$lib/messages/bazdid';
	import RangeControl from './RangeControl.svelte';
	import { frameErrors, SCREENS, useTree } from '$lib/screens';
	import { readRange, writeRange, type BazdidRange } from './range';

	let { children } = $props();

	const SECTIONS = ['overview', 'pages', 'sources', 'devices', 'places', 'clicks', 'paths', 'live'] as const;
	const href = (s: (typeof SECTIONS)[number]) => `${base}/bazdid${s === 'overview' ? '' : `/${s}`}${page.url.search}`;

	const path = $derived(page.url.pathname.replace(/\/$/, ''));
	const current = $derived(SECTIONS.find((s) => path === `${base}/bazdid${s === 'overview' ? '' : `/${s}`}`) ?? 'overview');
	const range = $derived(readRange(page.url.searchParams));

	// Trial: the overview's title from its document, behind the screen switch.
	const doc = SCREENS['bazdid-overview'];
	const header = useTree('bazdid-overview') && !frameErrors(doc).length ? doc.header : undefined;
	const head = $derived((current === 'overview' && header) || BAZDID);

	function change(r: BazdidRange) {
		void goto(`${path}${writeRange(r)}`, { replaceState: true, keepFocus: true, noScroll: true });
	}
</script>

<PageHeader title={head.title} description={head.description} />

<nav class="sections" aria-label={BAZDID.sections}>
	<ul>
		{#each SECTIONS as s (s)}
			<li><a href={href(s)} aria-current={current === s ? 'page' : undefined}>{BAZDID.section[s]}</a></li>
		{/each}
	</ul>
</nav>

{#if current !== 'live'}
	<RangeControl {range} showCompare={current === 'overview'} onchange={change} />
{/if}

<div class="body">
	{@render children()}
</div>

<p class="privacy">{BAZDID.privacy}</p>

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
	.body {
		display: flex;
		flex-direction: column;
		gap: calc(var(--space-gap-stack) * 2);
		margin-block-start: calc(var(--space-gap-stack) * 1.5);
	}
	.privacy {
		margin-block-start: calc(var(--space-gap-stack) * 2);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
