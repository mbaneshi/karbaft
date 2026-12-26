<script lang="ts">
	import { LOCALE, OFFERED, SERVED, offeredLocales, setLocale, type Locale } from '$lib/i18n';

	/** Every name is written in its own language, so each is findable whatever the page shows. */
	const LABELS: Record<Locale, string> = { fa: 'فارسی', en: 'English', pt: 'Português' };
	// What the site offers (its own list, or the default rule), plus the language already chosen.
	const OPTIONS: { code: Locale; label: string }[] = offeredLocales(OFFERED, SERVED, LOCALE).map((code) => ({
		code,
		label: LABELS[code]
	}));
</script>

<div class="lang" role="group" aria-label="Language / زبان">
	{#each OPTIONS as o (o.code)}
		<button
			type="button"
			lang={o.code}
			aria-pressed={LOCALE === o.code}
			disabled={LOCALE === o.code}
			onclick={() => setLocale(o.code)}>{o.label}</button
		>
	{/each}
</div>

<style>
	.lang {
		display: inline-flex;
		gap: var(--space-gap-inline);
	}
	button {
		font: inherit;
		padding-block: 0.25rem;
		padding-inline: 0.75rem;
		border: 1px solid currentColor;
		border-radius: var(--radius-pill);
		background: transparent;
		color: inherit;
		cursor: pointer;
	}
	button[aria-pressed='true'] {
		font-weight: 700;
		cursor: default;
	}
</style>
