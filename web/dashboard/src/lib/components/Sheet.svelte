<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Dialog } from 'bits-ui';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * A panel that slides in: from the inline start (`side="start"`, the
	 * frame's menu drawer) or the inline end, and always from the bottom on
	 * phones (`side="bottom"`, or any side under 768 px unless `side="start"`).
	 * Built on Bits UI's dialog, so focus is trapped and returned.
	 */
	let {
		open = $bindable(false),
		title,
		side = 'end',
		hideTitle = false,
		children,
		actions
	}: {
		open?: boolean;
		title: string;
		side?: 'start' | 'end' | 'bottom';
		hideTitle?: boolean;
		children?: Snippet;
		actions?: Snippet;
	} = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Portal>
		<Dialog.Overlay class="kit-scrim" />
		<Dialog.Content class="kit-sheet kit-sheet-{side}">
			<div class="kit-overlay-head">
				<Dialog.Title class={hideTitle ? 'kit-visually-hidden' : 'kit-overlay-title'}>{title}</Dialog.Title>
				<Dialog.Close class="kit-icon-btn" aria-label={KIT.close}><Icon name="close" /></Dialog.Close>
			</div>
			<div class="kit-overlay-body">{@render children?.()}</div>
			{#if actions}<div class="kit-overlay-actions">{@render actions()}</div>{/if}
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
