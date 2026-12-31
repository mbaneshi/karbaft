<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	import { ICONS } from './icons';
	import { KIT } from '$lib/messages/kit';
	import Threads from './Threads.svelte';

	let {
		title = KIT.emptyTitle,
		text,
		icon = 'empty',
		action
	}: { title?: string; text?: string; icon?: string; action?: Snippet } = $props();
</script>

<div class="empty">
	{#if icon === 'empty'}
		<Threads state="warp" />
	{:else}
		<span class="art"><Icon name={icon} size={40} weight={ICONS[icon]?.weights.includes('duotone') ? 'duotone' : 'regular'} /></span>
	{/if}
	<p class="title">{title}</p>
	{#if text}<p class="text">{text}</p>{/if}
	{#if action}<div class="action">{@render action()}</div>{/if}
</div>

<style>
	.empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 0.5rem;
		padding: 2.5rem 1rem;
		border: 1px dashed var(--color-border-default);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
	}
	.art {
		color: var(--color-text-muted);
	}
	.title {
		margin: 0;
		font-weight: 700;
		font-size: var(--font-size-lg);
	}
	.text {
		margin: 0;
		color: var(--color-text-muted);
		max-inline-size: 30rem;
	}
	.action {
		margin-block-start: 0.5rem;
	}
</style>
