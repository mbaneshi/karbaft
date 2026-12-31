<script lang="ts">
	import { deriveTheme, previewSite, type DerivedTheme, type SitePreview, type ThemeRefusal } from '$lib/api/settings';
	import { Problem } from '$lib/api';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { SETTINGS } from '$lib/messages/settings';
	import PreviewFrame from './PreviewFrame.svelte';
	import { phrase } from '$lib/phrase';

	const T = SETTINGS.preview;

	/**
	 * The theme screen's live preview (#107, polish note 31): the unsaved
	 * theme goes to `POST /v1/theme/derive` for the contrast verdict and to
	 * `POST /v1/theme/preview`, which draws one of the site's own pages with
	 * it (the same renderer and derivation the site uses; nothing is
	 * written). Requests are debounced and a newer edit cancels the one in
	 * flight. On a narrow screen the preview sits on top, sticky, and can be
	 * folded away (note 33).
	 */
	let {
		value,
		labels,
		onsuggest
	}: {
		value: Record<string, unknown>;
		/** Field name → Persian label, to name the colour a refusal is about. */
		labels: Record<string, string>;
		/** Use the nearest passing colour for a refused field. */
		onsuggest?: (field: string, colour: string) => void;
	} = $props();

	let derived = $state<DerivedTheme | null>(null);
	let shown = $state<SitePreview | null>(null);
	let refusal = $state<ThemeRefusal['refusal'] | null>(null);
	let failed = $state(false);
	let busy = $state(true);
	let page = $state('home');
	let open = $state(true);

	$effect(() => {
		const draft = $state.snapshot(value) as Record<string, unknown>;
		const slug = page;
		const ctl = new AbortController();
		busy = true;
		const t = setTimeout(async () => {
			// A 422 is a half-typed value: keep the last good preview.
			const soft = (e: unknown) => e instanceof Problem && e.status === 422;
			const [d, p] = await Promise.allSettled([deriveTheme(draft, ctl.signal), previewSite({ theme: draft, page: slug }, ctl.signal)]);
			if (ctl.signal.aborted) return;
			failed = false;
			if (d.status === 'fulfilled') {
				if (d.value.ok) {
					derived = d.value;
					refusal = null;
				} else refusal = d.value.refusal;
			} else failed ||= !soft(d.reason);
			if (p.status === 'fulfilled') shown = p.value;
			else failed ||= !soft(p.reason);
			busy = false;
		}, 250);
		return () => {
			clearTimeout(t);
			ctl.abort();
		};
	});
</script>

<section class="preview" aria-labelledby="theme-preview-title" aria-busy={busy}>
	<header>
		<h2 id="theme-preview-title">{T.title}</h2>
		<span class="note">{T.unsaved}</span>
		<span class="fold">
			<Button variant="quiet" aria-expanded={open} aria-controls="theme-preview-body" onclick={() => (open = !open)}
				>{open ? T.hide : T.show}</Button
			>
		</span>
	</header>

	{#if refusal}
		<div class="refusal" role="alert">
			<p>
				{phrase(SETTINGS.refusal, { label: labels[refusal.field] ?? labels.primary, ratio: faDigits(refusal.ratio), min: faDigits(refusal.min) })}
				<span dir="ltr" class="hex">{refusal.suggestion}</span>
			</p>
			{#if onsuggest}
				<Button onclick={() => onsuggest(refusal!.field, refusal!.suggestion)}>{SETTINGS.useSuggestion}</Button>
			{/if}
		</div>
	{:else if failed}
		<p class="note" role="status">{T.failed}</p>
	{/if}

	<div id="theme-preview-body" class="body" class:folded={!open}>
		{#if shown}
			<PreviewFrame idPrefix="theme-preview" html={shown.html} pages={shown.pages} bind:page height="var(--preview-height)" />
		{:else if busy}
			<p class="note" role="status">{T.loading}</p>
		{/if}
	</div>
	{#if derived && !refusal}
		<p class="note">
			{derived.verdict.adjusted > 0 ? phrase(T.adjusted, { n: derived.verdict.adjusted }) : T.contrastOk}
		</p>
	{/if}
</section>

<style>
	.preview {
		--preview-height: 36rem;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.fold {
		display: none;
		margin-inline-start: auto;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	/* Narrow screens: the preview is on top of the form, short, and can be folded. */
	@media (max-width: 63.99rem) {
		.preview {
			--preview-height: 42dvh;
		}
		.fold {
			display: inline-flex;
		}
		.body.folded {
			display: none;
		}
	}
	.refusal {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
		padding: 0.75rem var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-inline-start-width: 4px;
		border-radius: var(--radius-card);
	}
	.refusal p {
		margin: 0;
	}
	.hex {
		font-family: ui-monospace, monospace;
	}
</style>
