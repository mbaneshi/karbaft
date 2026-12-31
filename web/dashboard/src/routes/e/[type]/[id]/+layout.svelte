<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';

	/**
	 * Each record has a page of its own, begun anew: what one record's page still waits for (a reading, a save, a
	 * deletion) can only reach that page, never the record opened after it.
	 */
	let { children }: { children: Snippet } = $props();
</script>

{#key `${page.params.type}/${page.params.id}`}{@render children()}{/key}
