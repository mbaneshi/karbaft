<script lang="ts">
	import type { Component } from 'svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import { NETWORK_ERROR } from '$lib/api';

	/** A whole piece, loaded when a document draws it, so that no other page carries it. */
	let { load }: { load: () => Promise<{ default: Component }> } = $props();
</script>

{#await load() then { default: Piece }}
	<Piece />
{:catch}
	<!-- A second press loads the page anew, and with it the part that did not arrive. -->
	<ErrorPanel message={NETWORK_ERROR} onretry={() => location.reload()} />
{/await}
