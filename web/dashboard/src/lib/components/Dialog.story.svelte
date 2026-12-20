<script lang="ts">
	import Button from './Button.svelte';
	import Dialog from './Dialog.svelte';

	/**
	 * Catalog story for `Dialog` (FD-27): closed, with its own trigger (the
	 * dialog's `trigger` snippet, so Bits UI returns focus to it). `confirm`
	 * and `cancel` add the actions row; both close the dialog.
	 */
	let {
		triggerLabel,
		title,
		description,
		body,
		confirm,
		cancel,
		danger = false
	}: {
		triggerLabel: string;
		title: string;
		description?: string;
		body: string;
		confirm?: string;
		cancel?: string;
		danger?: boolean;
	} = $props();
	let open = $state(false);
</script>

<Dialog bind:open {title} {description}>
	{#snippet trigger(props)}<Button {...props} data-overlay-trigger>{triggerLabel}</Button>{/snippet}
	<p>{body}</p>
	{#snippet actions()}
		{#if cancel}<Button onclick={() => (open = false)}>{cancel}</Button>{/if}
		{#if confirm}<Button variant={danger ? 'danger' : 'primary'} onclick={() => (open = false)}>{confirm}</Button>{/if}
	{/snippet}
</Dialog>

<style>
	p {
		margin: 0;
	}
</style>
