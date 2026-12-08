<script lang="ts">
	import Button from './Button.svelte';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	/** A failure the person can act on: what happened, and a retry when one makes sense. */
	let {
		title = KIT.errorTitle,
		message,
		onretry
	}: { title?: string; message: string; onretry?: () => void | Promise<void> } = $props();

	let busy = $state(false);
	async function retry() {
		busy = true;
		try {
			await onretry?.();
		} finally {
			busy = false;
		}
	}
</script>

<div class="error-panel" role="alert">
	<span class="icon"><Icon name="alert" weight="fill" size={24} /></span>
	<div class="body">
		<p class="title">{title}</p>
		<p class="message">{message}</p>
		{#if onretry}<Button onclick={retry} loading={busy}>{KIT.retry}</Button>{/if}
	</div>
</div>

<style>
	.error-panel {
		display: flex;
		gap: 0.75rem;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-inline-start-width: 4px;
		border-radius: var(--radius-card);
		background: color-mix(in srgb, var(--color-state-danger) 7%, var(--color-surface-raised));
		color: var(--color-text-default);
	}
	.icon {
		color: var(--color-state-danger);
	}
	.body {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.4rem;
	}
	.title {
		margin: 0;
		font-weight: 700;
	}
	.message {
		margin: 0;
	}
</style>
