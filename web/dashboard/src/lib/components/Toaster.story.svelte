<script lang="ts">
	import { onDestroy } from 'svelte';
	import Button from './Button.svelte';
	import { toasts, type ToastTone } from './toast.svelte';

	/**
	 * Catalog story for `Toaster` (FD-27). The toaster is mounted once by the
	 * frame (`AppShell`) and shows the toast store, so this story renders no
	 * second toaster: its button puts `items` into the store, and the frame's
	 * toaster shows them. Its toasts stay until closed (`ms` 0), so none
	 * disappears between render and screenshot. Escape, and leaving the
	 * page, take this story's toasts away again (story-only; the toaster has
	 * no Escape of its own), so none leaks into the next fixture.
	 */
	let { triggerLabel, items }: { triggerLabel: string; items: { text: string; tone: ToastTone }[] } = $props();
	let shown = $state<number[]>([]);

	function show() {
		clear();
		shown = items.map((t) => toasts.show(t.text, t.tone, 0));
	}

	function clear() {
		for (const id of shown) toasts.dismiss(id);
		shown = [];
	}

	// Open while any of this story's toasts is still in the store (one may be closed by its own button).
	const open = $derived(shown.some((id) => toasts.items.some((t) => t.id === id)));

	onDestroy(clear);
</script>

<svelte:window
	onkeydown={(e) => {
		if (e.key === 'Escape' && open) clear();
	}}
/>

<div>
	<Button data-overlay-trigger data-state={open ? 'open' : 'closed'} onclick={show}>{triggerLabel}</Button>
</div>
