<script lang="ts">
	import { faDigits } from '$lib/components/digits';
	import { INBOX } from './messages';
	import PlainText from './PlainText.svelte';
	import Self from './PlainValue.svelte';
	import { isEmpty, photosOf } from './text';

	/** A proposed value in words and pictures, never as JSON. `labels` name a nested object's fields. */
	let { value, labels = {} }: { value: unknown; labels?: Record<string, string> } = $props();

	const photos = $derived(photosOf(value));
</script>

{#if isEmpty(value)}
	<span class="sub">{INBOX.empty_value}</span>
{:else if photos}
	<span class="photos">
		<span>{INBOX.photos(faDigits(photos.length))}</span>
		{#each photos as p, i (i)}
			{#if p.src}<img src={p.src} alt={p.alt} loading="lazy" />{/if}
			{#if p.alt}<PlainText text={p.alt} />{/if}
		{/each}
	</span>
{:else if typeof value === 'string'}
	<span dir="auto"><PlainText text={value} /></span>
{:else if typeof value === 'boolean'}
	<span>{value ? INBOX.yes : INBOX.no}</span>
{:else if Array.isArray(value)}
	<span class="rows">
		{#each value as item, i (i)}<span><Self value={item} {labels} /></span>{/each}
	</span>
{:else if typeof value === 'object'}
	<span class="rows">
		{#each Object.entries(value as Record<string, unknown>) as [name, item] (name)}
			<span><span class="sub">{labels[name] ?? name}:</span> <Self value={item} {labels} /></span>
		{/each}
	</span>
{:else}
	<bdi dir="ltr">{String(value)}</bdi>
{/if}

<style>
	.rows {
		display: flex;
		flex-direction: column;
	}
	.photos {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	img {
		inline-size: 4rem;
		block-size: 4rem;
		object-fit: cover;
		border-radius: var(--radius-control);
		border: 1px solid var(--color-border-default);
	}
	.sub {
		color: var(--color-text-muted);
	}
</style>
