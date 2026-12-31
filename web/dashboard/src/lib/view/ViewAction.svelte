<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';

	/** A button of the page's head that goes to a page of this dashboard. */
	let { label, href, may, icon }: Action = $props();
	const readOnly = useReadOnly();
</script>

{#if offered({ label, href, may }, readOnly())}
	<Button variant="primary" {icon} onclick={() => go({ label, href })}>{label}</Button>
{/if}
