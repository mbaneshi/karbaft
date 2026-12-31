<script lang="ts">
	import Select from '$lib/components/Select.svelte';
	import { SETTINGS } from '$lib/messages/settings';
	import { frameDoc } from './preview';
	import { phrase } from '$lib/phrase';

	const T = SETTINGS.preview;

	/**
	 * One of the site's own pages as the public renderer drew it (FD-27
	 * faithful preview), in a sandboxed frame: no scripts, no forms, links
	 * refused, so looking never changes or counts anything. The colour mode
	 * and, when there are several, the page are chosen here.
	 */
	let {
		html,
		height,
		pages = [],
		page = $bindable('home'),
		idPrefix
	}: {
		html: string;
		/** Block size of the frame, a CSS length. */
		height: string;
		pages?: { slug: string; title: string }[];
		page?: string;
		idPrefix: string;
	} = $props();

	let mode = $state<'light' | 'dark'>('light');
	const MODES = ['light', 'dark'] as const;
	const title = $derived(pages.find((p) => p.slug === page)?.title ?? pages[0]?.title ?? '');
	const options = $derived(pages.map((p) => ({ value: p.slug, label: p.title })));
</script>

<div class="tools">
	{#if pages.length > 1}
		<div class="page"><Select id="{idPrefix}-page" label={T.page} {options} bind:value={page} /></div>
	{/if}
	<div class="modes" role="group" aria-label={T.mode}>
		{#each MODES as m (m)}
			<button type="button" aria-pressed={mode === m} onclick={() => (mode = m)}>{m === 'light' ? T.light : T.dark}</button>
		{/each}
	</div>
</div>
<iframe
	class="frame"
	title={phrase(T.frame, { page: title })}
	sandbox="allow-same-origin"
	srcdoc={frameDoc(html, mode)}
	data-preview-mode={mode}
	style:block-size={height}
></iframe>

<style>
	.tools {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	.page {
		flex: 1 1 12rem;
	}
	.page :global(.kit-field) {
		margin-block-end: 0;
	}
	.modes {
		display: inline-flex;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-control);
		overflow: hidden;
	}
	.modes button {
		min-block-size: var(--size-touch);
		padding: 0 1rem;
		border: 0;
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		font: inherit;
		cursor: pointer;
	}
	.modes button + button {
		border-inline-start: 1px solid var(--color-border-strong);
	}
	.modes button[aria-pressed='true'] {
		background: var(--color-surface-inverse);
		color: var(--color-text-on-inverse);
		font-weight: 700;
	}
	.modes button:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -2px;
	}
	.frame {
		display: block;
		inline-size: 100%;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
</style>
