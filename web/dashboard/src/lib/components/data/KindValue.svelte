<script lang="ts">
	/** One value of a column that has a kind (kinds.ts), in a table cell or a detail line. */
	import { KIT_DATA } from '$lib/messages/kit-data';
	import { KIT } from '$lib/messages/kit';
	import Badge from '../Badge.svelte';
	import Icon from '../Icon.svelte';
	import { pictureOf, wordsOf, type Show } from './kinds';

	let { value, show }: { value: unknown; show: Show } = $props();

	const picture = $derived(show.as === 'image' ? pictureOf(value, show, 96) : null);
	const words = $derived(show.as === 'image' ? '' : wordsOf(value, show));
	const yes = $derived(value === true || value === 1 || value === 'true');
</script>

{#if show.as === 'image'}
	{#if picture}
		<img src={picture.src} alt={picture.alt} loading="lazy" decoding="async" />
	{:else}
		<span class="none"><Icon name="image" size={20} /><span class="kit-visually-hidden">{KIT.noPhoto}</span></span>
	{/if}
{:else if !words}
	<span aria-hidden="true">—</span><span class="kit-visually-hidden">{KIT_DATA.empty}</span>
{:else if show.as === 'yesno'}
	<Badge tone={yes ? show.yes.tone : show.no.tone}>{words}</Badge>
{:else}
	<bdi>{words}</bdi>
{/if}

<style>
	img {
		display: block;
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
		object-fit: cover;
		border-radius: var(--radius-card);
	}
	.none {
		color: var(--color-text-muted);
	}
</style>
