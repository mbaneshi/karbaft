<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { KIT } from '$lib/messages/kit';
	import { reloadedFor } from './refused';

	/**
	 * In place of a screen's content when its document is refused and no
	 * hand-written page is left: the menu and the frame stay. It offers one
	 * reload and never reloads by itself; after that it names the screen, for
	 * a report.
	 */
	let { screen }: { screen: string } = $props();

	const flag = $derived(reloadedFor(screen));
	const tried = $derived(flag.get());

	function reload() {
		flag.set();
		location.reload();
	}
</script>

{#if tried}
	<EmptyState title={KIT.screenNotShown(screen)} />
{:else}
	<EmptyState title={KIT.screenNewer}>
		{#snippet action()}
			<Button onclick={reload}>{KIT.screenReload}</Button>
		{/snippet}
	</EmptyState>
{/if}
