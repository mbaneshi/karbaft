<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';

	/** Each has a page of its own, begun anew: what one still waits for (a reading, a save) can never reach the next. */
	let { children }: { children: Snippet } = $props();
</script>

{#key page.params.group}{@render children()}{/key}
