<script lang="ts">
	import Button from './Button.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * What went wrong, in one line where the person was working: under a form
	 * after a failed save, or in place of a short list. A screen that could
	 * not load at all gets an `ErrorPanel`. Without a message it draws
	 * nothing, so the caller needs no `{#if}`.
	 */
	let {
		message,
		id,
		onretry
	}: {
		message?: string | null;
		/** For `aria-describedby` of the field the line is about. */
		id?: string;
		onretry?: () => void | Promise<void>;
	} = $props();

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

{#if message}
	<div class="error-line" role="alert">
		<p {id}>{message}</p>
		{#if onretry}<Button variant="quiet" onclick={retry} loading={busy}>{KIT.retry}</Button>{/if}
	</div>
{/if}

<style>
	.error-line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 var(--space-gap-inline);
		margin-block-end: var(--space-gap-inline);
		color: var(--color-state-danger);
	}
	p {
		margin: 0;
	}
</style>
