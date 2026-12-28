<script lang="ts">
	import type { Snippet } from 'svelte';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { guideFor, type ScreenGuideText } from '$lib/messages/guides';
	import { useFrameAction } from '$lib/frameAction.svelte';
	import Button from '../Button.svelte';
	import ScreenGuide from '../patterns/ScreenGuide.svelte';
	import { useReadOnly } from '$lib/readOnly';

	/** A screen's title, an optional one-line description and its actions (wrap on phones). */
	let {
		title,
		description,
		actions,
		foldGuide = false,
		noGuide = false,
		guideText
	}: {
		title: string;
		description?: string;
		actions?: Snippet;
		/** The screen is in use: its guide is one line. */
		foldGuide?: boolean;
		/** The screen's feature is not on: nothing to explain. */
		noGuide?: boolean;
		/** Said instead of the address's own guide, where what is on changes it. */
		guideText?: ScreenGuideText;
	} = $props();

	/** A screen that may only be read teaches nobody to make something. */
	const readOnly = useReadOnly();
	/** What the page's content hands to its header (a list's "new"). */
	const frame = useFrameAction();

	// The gallery and tests may render a header with no address: then there is no guide.
	const path = $derived(page.url?.pathname.slice((base ?? '').length).replace(/(?<=.)\/$/, '') || '/');
	const guide = $derived(page.url ? (guideText ?? guideFor(path)) : null);
</script>

<header class="page-header">
	<div class="text">
		<h1>{title}</h1>
		{#if description}<p>{description}</p>{/if}
	</div>
	{#if actions || frame?.action}
		<div class="actions">
			{@render actions?.()}
			{#if frame?.action}<Button variant="primary" icon="plus" onclick={frame.action.run}>{frame.action.label}</Button>{/if}
		</div>
	{/if}
</header>
{#if guide && !noGuide && !readOnly()}<ScreenGuide {path} text={guide} shown={description} folded={foldGuide} />{/if}

<style>
	.page-header {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	h1 {
		margin: 0;
		font-size: var(--font-size-xl);
		color: var(--color-text-brand);
	}
	p {
		margin: 0.25rem 0 0;
		color: var(--color-text-muted);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
