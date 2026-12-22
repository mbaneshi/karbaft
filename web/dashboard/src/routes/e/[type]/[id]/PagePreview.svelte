<script lang="ts">
	import { previewSite, type SitePreview } from '$lib/api/settings';
	import { Problem } from '$lib/api';
	import { pruneEmpty } from '$lib/entityPayload';
	import PreviewFrame from '../../../settings/PreviewFrame.svelte';
	import { PAGE_PREVIEW } from '$lib/messages/pagePreview';

	/**
	 * The page as the public renderer draws it, from what is typed and not
	 * yet saved (`draft_page` of `POST /v1/theme/preview`). Edits are
	 * debounced; a newer edit cancels the one in flight; a half-typed draft
	 * (422) keeps the last good picture; nothing is written. The draft goes
	 * as a save would send it: an optional field left empty is absent.
	 */
	let { draft }: { draft: { slug: string; title: string; doc: unknown } } = $props();

	let shown = $state<SitePreview | null>(null);
	let busy = $state(true);
	let failed = $state(false);
	let incomplete = $state(false);
	let width = $state<'phone' | 'desktop'>('desktop');

	$effect(() => {
		const typed = $state.snapshot(draft);
		const body = { ...typed, doc: pruneEmpty(typed.doc) };
		const ctl = new AbortController();
		busy = true;
		const t = setTimeout(async () => {
			try {
				const p = await previewSite({ draft_page: body }, ctl.signal);
				if (ctl.signal.aborted) return;
				shown = p;
				failed = false;
				incomplete = false;
			} catch (e) {
				if (ctl.signal.aborted) return;
				// A 422 is a half-typed value: the last good picture stays,
				// and the person is told why it does not follow the edit.
				if (e instanceof Problem && e.status === 422) incomplete = true;
				else failed = true;
			} finally {
				if (!ctl.signal.aborted) busy = false;
			}
		}, 300);
		return () => {
			clearTimeout(t);
			ctl.abort();
		};
	});
</script>

<section class="preview" aria-label={PAGE_PREVIEW.title} aria-busy={busy}>
	<div class="widths" role="group" aria-label={PAGE_PREVIEW.width}>
		<button type="button" aria-pressed={width === 'phone'} onclick={() => (width = 'phone')}>{PAGE_PREVIEW.phone}</button>
		<button type="button" aria-pressed={width === 'desktop'} onclick={() => (width = 'desktop')}>{PAGE_PREVIEW.desktop}</button>
	</div>
	{#if failed}<p class="note" role="status">{PAGE_PREVIEW.failed}</p>
	{:else if incomplete}<p class="note" role="status">{PAGE_PREVIEW.incomplete}</p>{/if}
	<div class="stage" data-width={width}>
		{#if shown}
			<PreviewFrame idPrefix="page-preview" html={shown.html} height="40rem" />
		{:else if busy}
			<p class="note" role="status">{PAGE_PREVIEW.loading}</p>
		{/if}
	</div>
</section>

<style>
	.preview {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.widths {
		display: flex;
		gap: var(--space-gap-inline);
	}
	.widths button {
		min-block-size: var(--size-touch);
		padding-inline: 1rem;
		font: inherit;
		color: inherit;
		background: none;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-pill);
		cursor: pointer;
	}
	.widths button[aria-pressed='true'] {
		background: var(--color-surface-selected);
		border-color: var(--color-text-brand);
	}
	.stage[data-width='phone'] {
		max-inline-size: 23.5rem;
		margin-inline: auto;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
