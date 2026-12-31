<script lang="ts">
	import { base } from '$app/paths';
	import { previewSite, schema, type SitePreview } from '$lib/api/settings';
	import { Problem } from '$lib/api';
	import Link from '$lib/components/Link.svelte';
	import { SETTINGS } from '$lib/messages/settings';
	import PreviewFrame from './PreviewFrame.svelte';
	import { phrase } from '$lib/phrase';

	const T = SETTINGS.header;

	/**
	 * The site screen's live header (polish notes 22 and 25): the top of
	 * the site's own home page drawn with the unsaved name, tagline, logo
	 * and tab icon (`POST /v1/theme/preview`, nothing written), and the
	 * brand colours actually in effect, which come from the theme group.
	 */
	let { value }: { value: Record<string, unknown> } = $props();

	/** The theme group's own label (as the menu shows it), to say where colours are set. */
	let themeLabel = $state('');
	schema().then(
		(s) => (themeLabel = s.groups.find((g) => g.group === 'theme')?.label ?? ''),
		() => {}
	);

	let shown = $state<SitePreview | null>(null);
	let failed = $state(false);
	let busy = $state(true);

	$effect(() => {
		const draft = $state.snapshot(value) as Record<string, unknown>;
		const ctl = new AbortController();
		busy = true;
		const t = setTimeout(async () => {
			try {
				shown = await previewSite({ site: draft }, ctl.signal);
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

	const swatches = $derived(
		shown?.colors
			? [
					{ label: T.primary, hex: shown.colors.primary },
					{ label: T.accent, hex: shown.colors.accent }
				]
			: []
	);
</script>

<section class="header-preview" aria-labelledby="header-preview-title" aria-busy={busy}>
	<h2 id="header-preview-title">{T.title}</h2>
	<p class="note">{T.hint}</p>
	{#if failed}<p class="note" role="status">{SETTINGS.preview.failed}</p>{/if}
	{#if shown}
		<PreviewFrame idPrefix="header-preview" html={shown.html} height="18rem" />
	{:else if busy}
		<p class="note" role="status">{SETTINGS.preview.loading}</p>
	{/if}

	{#if swatches.length && themeLabel}
		<div class="colors" data-effective-colors>
			<h3>{T.colors}</h3>
			<ul>
				{#each swatches as s (s.label)}
					<li><span class="swatch" style:background-color={s.hex}></span>{s.label} <span class="hex" dir="ltr">{s.hex.toUpperCase()}</span></li>
				{/each}
			</ul>
			<p class="note">{phrase(T.colorsFrom, { theme: themeLabel })}</p>
			<p><Link href="{base}/settings/theme">{phrase(T.toTheme, { theme: themeLabel })}</Link></p>
		</div>
	{/if}
</section>

<style>
	.header-preview {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	h3 {
		margin: 0;
		font-size: var(--font-size-md);
	}
	p {
		margin: 0;
	}
	.note {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.colors {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
	}
	.swatch {
		inline-size: 1.5rem;
		block-size: 1.5rem;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-control);
	}
	.hex {
		font-family: ui-monospace, monospace;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
