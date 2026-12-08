<script lang="ts">
	import { deriveTheme, type DerivedTheme, type ThemeRefusal } from '$lib/api/settings';
	import { Problem } from '$lib/api';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { SETTINGS } from '$lib/messages/settings';
	import { themeVars } from './preview';

	const T = SETTINGS.preview;

	/**
	 * The theme screen's live preview (#107): the unsaved theme goes to
	 * `POST /v1/theme/derive` (the same Rust derivation the site renders
	 * with; nothing is written) and a sample of the public site is drawn
	 * from the tokens it returns, in light and dark. Requests are debounced
	 * and a newer edit cancels the one in flight.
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
	let refusal = $state<ThemeRefusal['refusal'] | null>(null);
	let failed = $state(false);
	let busy = $state(true);

	$effect(() => {
		const draft = $state.snapshot(value) as Record<string, unknown>;
		const ctl = new AbortController();
		busy = true;
		const t = setTimeout(async () => {
			try {
				const r = await deriveTheme(draft, ctl.signal);
				if (r.ok) {
					derived = r;
					refusal = null;
				} else refusal = r.refusal;
				failed = false;
			} catch (e) {
				if (ctl.signal.aborted) return;
				// A 422 is a half-typed value: keep the last good preview.
				failed = !(e instanceof Problem && e.status === 422);
			}
			busy = false;
		}, 250);
		return () => {
			clearTimeout(t);
			ctl.abort();
		};
	});

	const MODES = ['light', 'dark'] as const;
</script>

<section class="preview" aria-labelledby="theme-preview-title" aria-busy={busy}>
	<header>
		<h2 id="theme-preview-title">{T.title}</h2>
		<span class="note">{T.unsaved}</span>
	</header>

	{#if refusal}
		<div class="refusal" role="alert">
			<p>
				{SETTINGS.refusal(labels[refusal.field] ?? labels.primary, faDigits(refusal.ratio), faDigits(refusal.min))}
				<span dir="ltr" class="hex">{refusal.suggestion}</span>
			</p>
			{#if onsuggest}
				<Button onclick={() => onsuggest(refusal!.field, refusal!.suggestion)}>{SETTINGS.useSuggestion}</Button>
			{/if}
		</div>
	{:else if failed}
		<p class="note" role="status">{T.failed}</p>
	{/if}

	{#if derived}
		<div class="modes">
			{#each MODES as mode (mode)}
				<figure class="site" style={themeVars(derived, mode)} data-preview-mode={mode}>
					<figcaption>{mode === 'light' ? T.light : T.dark}</figcaption>
					<div class="sample-page">
						<h3 class="heading">{T.sampleHeading}</h3>
						<p class="text">{T.sampleText}</p>
						<div class="buttons">
							<span class="btn primary">{T.primary}</span>
							<span class="btn secondary">{T.secondary}</span>
						</div>
						<div class="sample-card">
							<h4>{T.cardTitle}</h4>
							<p>{T.cardText}</p>
						</div>
						<span class="link">{T.link}</span>
					</div>
				</figure>
			{/each}
		</div>
		{#if !refusal}
			<p class="note">
				{derived.verdict.adjusted > 0 ? T.adjusted(faDigits(derived.verdict.adjusted)) : T.contrastOk}
			</p>
		{/if}
	{:else if busy}
		<p class="note" role="status">{T.loading}</p>
	{/if}
</section>

<style>
	.preview {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	header {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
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
	.modes {
		display: grid;
		gap: var(--space-gap-stack);
	}
	/*
	 * The sample mirrors the public theme's rules (themes/default/base.html):
	 * inside each figure, every token is the derived value for that mode.
	 */
	.site {
		margin: 0;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		overflow: hidden;
		background: var(--color-surface-page);
		color: var(--color-text-default);
		font-family: var(--font-body);
		line-height: 1.8;
	}
	figcaption {
		padding: 0.25rem var(--space-inset-card);
		border-block-end: 1px solid var(--color-border-default);
		background: var(--color-surface-sunken);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.sample-page {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		padding: var(--space-inset-card);
	}
	.heading,
	h4 {
		margin: 0;
		font-family: var(--font-heading);
		font-weight: var(--font-heading-weight);
		color: var(--color-text-brand);
		line-height: 1.4;
	}
	.heading {
		font-size: var(--font-size-xl);
	}
	h4 {
		font-size: var(--font-size-lg);
	}
	.text,
	.sample-card p {
		margin: 0;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	.btn {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding: 0 1.4rem;
		border: 1px solid var(--color-accent-edge);
		border-radius: var(--radius-control);
		font-weight: 700;
	}
	.primary {
		background: var(--color-accent-default);
		color: var(--color-accent-on-accent);
	}
	.secondary {
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		border-color: var(--color-border-strong);
	}
	.sample-card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	.link {
		color: var(--color-text-brand);
		text-decoration: underline;
		align-self: flex-start;
	}
</style>
