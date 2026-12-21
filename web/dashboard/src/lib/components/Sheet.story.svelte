<script lang="ts">
	import Button from './Button.svelte';
	import Sheet from './Sheet.svelte';

	/**
	 * Catalog story for `Sheet` (FD-27): closed, with a button that opens it.
	 * The sheet has no trigger of its own, so this button reports its state
	 * the way a Bits UI trigger does; Bits UI returns focus to it on close.
	 */
	let {
		triggerLabel,
		title,
		side = 'end',
		body,
		action
	}: { triggerLabel: string; title: string; side?: 'start' | 'end' | 'bottom'; body: string; action?: string } = $props();
	let open = $state(false);
</script>

<div>
	<Button
		data-overlay-trigger
		data-state={open ? 'open' : 'closed'}
		aria-haspopup="dialog"
		aria-expanded={open}
		onclick={() => (open = true)}>{triggerLabel}</Button
	>
</div>
<Sheet bind:open {title} {side}>
	<p>{body}</p>
	{#snippet actions()}
		{#if action}<Button variant="primary" onclick={() => (open = false)}>{action}</Button>{/if}
	{/snippet}
</Sheet>

<style>
	p {
		margin: 0;
	}
</style>
