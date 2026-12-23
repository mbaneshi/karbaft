<script lang="ts">
	import Badge from './Badge.svelte';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

	/**
	 * A card for a thing people know by its picture (a product, a room, a
	 * dish): the photo, its name, one line under it, one emphasised value and
	 * a few status words. With `href` the whole card is one link named by the
	 * title. No photo, or one that fails to load, shows a quiet placeholder.
	 */
	let {
		title,
		href,
		image,
		alt = '',
		note,
		value,
		badges = []
	}: {
		title: string;
		href?: string;
		/** The photo's address on the site's own origin. */
		image?: string | null;
		/** Text for the photo; empty when the title says it all. */
		alt?: string;
		/** A muted line under the title (a category, a code). */
		note?: string;
		/** The emphasised line, already formatted (a price). */
		value?: string;
		badges?: { text: string; tone?: Tone }[];
	} = $props();

	let failed = $state<string | null>(null);
	const shown = $derived(image && failed !== image ? image : null);
</script>

<article class="photo-card" class:linked={!!href}>
	<div class="photo">
		{#if shown}
			<img src={shown} {alt} loading="lazy" decoding="async" onerror={() => (failed = shown)} />
		{:else}
			<span class="none"><Icon name="image" size={32} /><span class="kit-visually-hidden">{KIT.noPhoto}</span></span>
		{/if}
	</div>
	<div class="body">
		<p class="title">
			{#if href}<a {href}>{title}</a>{:else}{title}{/if}
		</p>
		{#if note}<p class="note">{note}</p>{/if}
		{#if value}<p class="value">{value}</p>{/if}
		{#if badges.length}
			<p class="badges">
				{#each badges as b (b.text)}<Badge tone={b.tone}>{b.text}</Badge>{/each}
			</p>
		{/if}
	</div>
</article>

<style>
	.photo-card {
		position: relative;
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		max-inline-size: 22rem;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		overflow: hidden;
	}
	.linked:hover {
		border-color: var(--color-border-strong);
	}
	.linked:focus-within {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.photo {
		display: grid;
		place-items: center;
		aspect-ratio: 4 / 3;
		background: var(--color-surface-sunken);
		color: var(--color-text-muted);
		overflow: hidden;
	}
	.photo img {
		display: block;
		inline-size: 100%;
		block-size: 100%;
		object-fit: cover;
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: var(--space-inset-card);
		min-inline-size: 0;
	}
	p {
		margin: 0;
	}
	.title {
		font-weight: 700;
		overflow-wrap: anywhere;
	}
	.title a {
		color: inherit;
		text-decoration: none;
		outline: none;
	}
	/* The whole card is the link's target. */
	.title a::after {
		content: '';
		position: absolute;
		inset: 0;
	}
	.linked:hover .title a {
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.note {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
		overflow-wrap: anywhere;
	}
	.value {
		font-weight: 600;
	}
	.badges {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
		margin-block-start: 0.25rem;
	}
</style>
