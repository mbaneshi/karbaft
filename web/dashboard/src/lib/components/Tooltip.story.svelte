<script lang="ts">
	import Button from './Button.svelte';
	import Tooltip from './Tooltip.svelte';

	/** Catalog story for `Tooltip` (FD-27): a kit button that spreads the trigger props the tooltip hands it. */
	let {
		text,
		side = 'top',
		triggerLabel,
		icon
	}: { text: string; side?: 'top' | 'right' | 'bottom' | 'left'; triggerLabel: string; icon?: string } = $props();
</script>

<div>
	<Tooltip {text} {side}>
		{#snippet children(props)}<Button {...props} {icon} data-overlay-trigger>{triggerLabel}</Button>{/snippet}
	</Tooltip>
</div>
