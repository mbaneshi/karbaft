<script lang="ts">
	import { LOCALE, SERVED, setLocale, type Locale } from '$lib/i18n';

	/** Both names are written in their own language, so each is findable whatever the page shows. */
	const OPTIONS: { code: Locale; label: string }[] = [
		{ code: 'fa', label: 'فارسی' },
		{ code: 'en', label: 'English' },
		// Portuguese is offered on a Portuguese site, or to a person who already chose it.
		...(SERVED === 'pt' || LOCALE === 'pt' ? [{ code: 'pt' as Locale, label: 'Português' }] : [])
	];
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
