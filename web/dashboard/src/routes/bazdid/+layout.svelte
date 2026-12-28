<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import type { ComponentProps } from 'svelte';
	import { PageHeader } from '$lib/components';
	import ViewFootnote from '$lib/view/ViewFootnote.svelte';
	import ViewTabs from '$lib/view/ViewTabs.svelte';
	import { BAZDID } from '$lib/messages/bazdid';
	import RangeControl from './RangeControl.svelte';
	import { draws, fill, SCREENS } from '$lib/screens';
	import { readRange, writeRange, type BazdidRange } from './range';

	let { children } = $props();

	const SECTIONS = ['overview', 'pages', 'sources', 'devices', 'places', 'clicks', 'paths', 'live'] as const;

	const path = $derived(page.url.pathname.replace(/\/$/, ''));
	const current = $derived(SECTIONS.find((s) => path === `${base}/bazdid${s === 'overview' ? '' : `/${s}`}`) ?? 'overview');
	const range = $derived(readRange(page.url.searchParams));

	/**
	 * The frame of the area's pages (title, tabs, note) from the overview's
	 * screen document, drawn here block by block. A document that does not draw
	 * leaves the frame as it is written here.
	 */
	const document = SCREENS['bazdid-overview'];
	const framed = draws(document);
	const here = $derived(`/bazdid${current === 'overview' ? '' : `/${current}`}`);
	const blocks = $derived(framed ? fill(document, { current: here, query: page.url.search }).children! : []);
	const block = (type: string) => blocks.find((n) => n.type === type)?.props;

	const head = $derived((current === 'overview' && framed && document.header) || BAZDID);
	const links = SECTIONS.map((s) => ({ label: BAZDID.section[s], href: `/bazdid${s === 'overview' ? '' : `/${s}`}` }));
	const tabs = $derived((block('view-tabs') ?? { label: BAZDID.sections, links, current: here, query: page.url.search }) as ComponentProps<typeof ViewTabs>);
	const note = $derived((block('view-footnote') ?? { text: BAZDID.privacy }) as ComponentProps<typeof ViewFootnote>);

	function change(r: BazdidRange) {
		void goto(`${path}${writeRange(r)}`, { replaceState: true, keepFocus: true, noScroll: true });
	}
</script>

<PageHeader title={head.title} description={head.description} />

<ViewTabs {...tabs} />

{#if current !== 'live'}
	<RangeControl {range} showCompare={current === 'overview'} onchange={change} />
{/if}

<div class="body">
	{@render children()}
</div>

<ViewFootnote {...note} />

<style>
	.body {
		display: flex;
		flex-direction: column;
		gap: calc(var(--space-gap-stack) * 2);
		margin-block-start: calc(var(--space-gap-stack) * 1.5);
	}
</style>
