<script lang="ts">
	import type { Snippet } from 'svelte';
	import { useReadOnly } from '$lib/readOnly';

	/** Writing controls: absent while the screen is read-only; `frozen` keeps them in sight and dead. */
	let { children, frozen = false }: { children: Snippet; frozen?: boolean } = $props();
	const readOnly = useReadOnly();
</script>

{#if !readOnly()}
	{@render children()}
{:else if frozen}
	<fieldset disabled>{@render children()}</fieldset>
{/if}

<style>
	fieldset {
		display: contents;
	}
</style>
