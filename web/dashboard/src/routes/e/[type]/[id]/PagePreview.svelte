<script module lang="ts">
	import type { SitePreview as Answer } from '$lib/api/settings';

	/**
	 * The last answer, with the exact draft it answered. The editor draws this component in one of
	 * two places by the window's width, so a window that crosses that width (or is resized to
	 * nothing for a moment while a full-page picture is taken) unmounts it and mounts it again:
	 * with this, the new one opens on the picture the old one had, for the same draft, and asks
	 * again behind it, instead of dropping to «loading» for as long as the request takes.
	 */
	let kept: { key: string; answer: Answer } | null = null;

	/** For tests: nothing is kept from an earlier one. */
	export function forgetKeptPreview() {
		kept = null;
	}
</script>

<script lang="ts">
	import { untrack } from 'svelte';
	import { previewSite, type SitePreview } from '$lib/api/settings';
	import { Problem } from '$lib/api';
	import { faDigits } from '$lib/components/digits';
	import { pruneEmpty } from '$lib/entityPayload';
	import type { BlockDef } from '$lib/types';
	import { badPart } from './badPart';
	import PreviewFrame from '../../../settings/PreviewFrame.svelte';
	import { PAGE_PREVIEW } from '$lib/messages/pagePreview';

	/**
	 * The page as the public renderer draws it, from what is typed and not
	 * yet saved (`draft_page` of `POST /v1/theme/preview`). Edits are
	 * debounced; a newer edit cancels the one in flight; a half-typed draft
	 * (422) keeps the last good picture; nothing is written. The draft goes
	 * as a save would send it: an optional field left empty is absent.
	 */
	let { draft, blocks = [] }: { draft: { slug: string; title: string; doc: unknown }; blocks?: BlockDef[] } = $props();

	/** The draft as a save would send it: an optional field left empty is absent. */
	const bodyOf = (d: { slug: string; title: string; doc: unknown }) => {
		const typed = $state.snapshot(d);
		return { ...typed, doc: pruneEmpty(typed.doc) };
	};
	let shown = $state<SitePreview | null>(untrack(() => (kept && kept.key === JSON.stringify(bodyOf(draft)) ? kept.answer : null)));
	let busy = $state(true);
	let failed = $state(false);
	/** What the server refuses in the draft, or null while it accepts it. */
	let refused = $state<{ named: string; more: number } | null>(null);
	let width = $state<'phone' | 'desktop'>('desktop');

	/** Names the block and field the server points at first, and counts the rest. */
	function explain(e: Problem, doc: unknown) {
		const pointers = Object.keys(e.error_codes ?? {});
		const bad = badPart(pointers[0], doc, blocks);
		const named = bad ? PAGE_PREVIEW.badField(faDigits(bad.section), bad.block, bad.field) : PAGE_PREVIEW.incomplete;
		return { named, more: bad ? pointers.length - 1 : 0 };
	}

	$effect(() => {
		const body = bodyOf(draft);
		const key = JSON.stringify(body);
		const ctl = new AbortController();
		busy = true;
		const t = setTimeout(async () => {
			try {
				const p = await previewSite({ draft_page: body }, ctl.signal);
				if (ctl.signal.aborted) return;
				shown = p;
				kept = { key, answer: p };
				failed = false;
				refused = null;
			} catch (e) {
				if (ctl.signal.aborted) return;
				// A 422 is a half-typed value: the last good picture stays,
				// and the person is told why it does not follow the edit.
				if (e instanceof Problem && e.status === 422) refused = explain(e, body.doc);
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
	{#if failed}<p class="notice" role="status">{PAGE_PREVIEW.failed}</p>
	{:else if refused}
		<p class="notice" role="status">
			{refused.named}
			{#if refused.more > 0}{PAGE_PREVIEW.more(faDigits(refused.more))}{/if}
			{#if shown}{PAGE_PREVIEW.stale}{/if}
		</p>
	{/if}
	<div class="stage" data-width={width} data-stale={refused ? '' : undefined}>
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
	/* The picture is of an earlier draft: it must not pass for the current one. */
	.stage[data-stale] {
		opacity: 0.35;
		filter: grayscale(1);
	}
	.stage[data-width='phone'] {
		max-inline-size: 23.5rem;
		margin-inline: auto;
	}
	.notice {
		margin: 0;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
