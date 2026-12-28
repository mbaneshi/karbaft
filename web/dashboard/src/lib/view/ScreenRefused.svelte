<script lang="ts">
	import type { Snippet } from 'svelte';
	import Button from '$lib/components/Button.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { KIT } from '$lib/messages/kit';
	import { reloadedFor } from './refused';

	/**
	 * Around a screen's content when no hand-written page is left. It draws the
	 * content when the document draws (`ok`); when it does not, or the tree
	 * fails as it draws, it says so in place of the content: the menu and the
	 * frame stay. It offers one reload and never reloads by itself; after that
	 * it names the screen, for a report.
	 */
	let { screen, ok = false, children }: { screen: string; ok?: boolean; children?: Snippet } = $props();

	function reload() {
		reloadedFor(screen).set();
		location.reload();
	}
</script>

{#snippet refused()}
	{const tried = $derived(reloadedFor(screen).get())}
	{#snippet again()}<Button onclick={reload}>{KIT.screenReload}</Button>{/snippet}
	<EmptyState title={tried ? KIT.screenNotShown(screen) : KIT.screenNewer} action={tried ? undefined : again} />
{/snippet}

{#if ok}
	<svelte:boundary failed={refused}>{@render children?.()}</svelte:boundary>
{:else}
	{@render refused()}
{/if}
