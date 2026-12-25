<script lang="ts">
	import { LOCALE } from '$lib/i18n';
	/** A person's initials (or a picture from the site's own origin). */
	let {
		name,
		src,
		size = 2.5,
		decorative = false
	}: { name: string; src?: string; size?: number; /** Next to the visible name: hide from screen readers. */ decorative?: boolean } = $props();

	let failed = $state(false);
	const initials = $derived(
		name
			.trim()
			.split(/\s+/)
			.slice(0, 2)
			.map((w) => w[0] ?? '')
			.join('')
			.toUpperCase() || (LOCALE === 'en' ? '?' : '؟')
	);
</script>

<span class="avatar" style:inline-size="{size}rem" style:block-size="{size}rem" role={decorative ? undefined : 'img'} aria-label={decorative ? undefined : name} aria-hidden={decorative || undefined}>
	{#if src && !failed}
		<img {src} alt="" onerror={() => (failed = true)} />
	{:else}
		<span aria-hidden="true">{initials}</span>
	{/if}
</span>

<style>
	.avatar {
		display: inline-grid;
		place-items: center;
		flex: none;
		overflow: hidden;
		border-radius: 50%;
		background: var(--color-surface-selected);
		color: var(--color-text-brand);
		font-weight: 700;
		font-size: var(--font-size-sm);
	}
	img {
		inline-size: 100%;
		block-size: 100%;
		object-fit: cover;
	}
</style>
