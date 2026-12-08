<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Dialog } from 'bits-ui';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	/** A modal dialog (Bits UI: focus trap, Escape, focus return). `actions` sits at the bottom. */
	let {
		open = $bindable(false),
		title,
		description,
		trigger,
		children,
		actions
	}: {
		open?: boolean;
		title: string;
		description?: string;
		/** Optional trigger; receives the props to spread on your button. */
		trigger?: Snippet<[Record<string, unknown>]>;
		children?: Snippet;
		actions?: Snippet;
	} = $props();
</script>

<Dialog.Root bind:open>
	{#if trigger}
		<Dialog.Trigger>
			{#snippet child({ props })}{@render trigger(props)}{/snippet}
		</Dialog.Trigger>
	{/if}
	<Dialog.Portal>
		<Dialog.Overlay class="kit-scrim" />
		<Dialog.Content class="kit-dialog">
			<div class="kit-overlay-head">
				<Dialog.Title class="kit-overlay-title">{title}</Dialog.Title>
				<Dialog.Close class="kit-icon-btn" aria-label={KIT.close}><Icon name="close" /></Dialog.Close>
			</div>
			{#if description}<Dialog.Description class="kit-overlay-desc">{description}</Dialog.Description>{/if}
			<div class="kit-overlay-body">{@render children?.()}</div>
			{#if actions}<div class="kit-overlay-actions">{@render actions()}</div>{/if}
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
