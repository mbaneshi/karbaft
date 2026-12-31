<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import type { ComponentProps } from 'svelte';
	import { PageHeader } from '$lib/components';
	import ViewRange from '$lib/view/ViewRange.svelte';
	import ViewFootnote from '$lib/view/ViewFootnote.svelte';
	import ViewTabs from '$lib/view/ViewTabs.svelte';
	import { BAZDID } from '$lib/messages/bazdid';
	import { draws, fill, SCREENS } from '$lib/screens';

	let { children } = $props();

	const SECTIONS = ['overview', 'pages', 'sources', 'devices', 'places', 'clicks', 'paths', 'live'] as const;

	const path = $derived(page.url.pathname.replace(/\/$/, ''));
	const current = $derived(SECTIONS.find((s) => path === `${base}/bazdid${s === 'overview' ? '' : `/${s}`}`) ?? 'overview');

	/**
	 * The frame of the area's pages (title, tabs, range, note) from the overview's
	 * screen document, drawn here block by block. A document that does not draw
	 * leaves the frame as it is written here.
	 */
	const document = SCREENS['bazdid-overview'];
	const framed = draws(document);
	const here = $derived(`bazdid-${current}`);
	const blocks = $derived(framed ? fill(document, { current: here, query: page.url.search }).children! : []);
	const block = (type: string) => blocks.find((n) => n.type === type)?.props;

	const head = $derived((current === 'overview' && framed && document.header) || BAZDID);
	const links = SECTIONS.map((s) => ({ label: BAZDID.section[s], to: `bazdid-${s}` }));
	const tabs = $derived((block('view-tabs') ?? { label: BAZDID.sections, links, current: here, query: page.url.search }) as ComponentProps<typeof ViewTabs>);
	const span = $derived((block('view-range') ?? { label: BAZDID.range }) as ComponentProps<typeof ViewRange>);
	const note = $derived((block('view-footnote') ?? { text: BAZDID.privacy }) as ComponentProps<typeof ViewFootnote>);
</script>

<PageHeader title={head.title} description={head.description} />

<ViewTabs {...tabs} />

{#if current !== 'live'}
	<ViewRange label={span.label} compare={current === 'overview'} />
{/if}

<div class="body">
	{@render children()}
</div>

<div class="note"><ViewFootnote {...note} /></div>

<style>
	.note {
		margin-block: calc(var(--space-gap-stack) * 2) var(--font-size-sm);
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: calc(var(--space-gap-stack) * 2);
		margin-block-start: calc(var(--space-gap-stack) * 1.5);
	}
</style>
