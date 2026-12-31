<script lang="ts">
	import { getContext } from 'svelte';
	import Button from '$lib/components/Button.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';
	import { OFF_TYPES } from './reads';

	/** A button of the page's head that goes to a page of this dashboard. */
	let { label, href, may, icon }: Action = $props();
	const readOnly = useReadOnly();
	const offTypes = getContext<Set<string> | undefined>(OFF_TYPES);
	// A button that writes a record type a list here found switched off is not offered.
	const gone = $derived(!!may && !!offTypes?.has(may.split(':')[0]));
</script>

{#if !gone && offered({ label, href, may }, readOnly())}
	<Button variant="primary" {icon} onclick={() => go({ label, href })}>{label}</Button>
{/if}
