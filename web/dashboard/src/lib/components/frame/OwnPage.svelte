<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';

	/**
	 * A page of its own for each address: it begins anew when a parameter of the address changes (another record,
	 * another group), so what one still waits for, a reading or a save, can never reach the next. The query is no
	 * other page: a filter or a page of a list stays where it is. Nor is another route named here: the router
	 * changes the page itself, and a frame that several routes share (Bazdid's) stands on purpose.
	 */
	let { children }: { children: Snippet } = $props();
</script>

{#key JSON.stringify(page.params ?? {})}{@render children()}{/key}
