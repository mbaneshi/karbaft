<script lang="ts">
	import { base } from '$app/paths';
	import Button from '$lib/components/Button.svelte';
	import FramedLink from '$lib/components/FramedLink.svelte';
	import Link from '$lib/components/Link.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';

	/** A button of the page's head that goes to a page of this dashboard. */
	let { label, href, may, icon, look }: Action = $props();
	const readOnly = useReadOnly();
</script>

{#if offered({ label, href, may }, readOnly())}
	{#if look === 'link'}
		<Link href="{base}{href}">{label}</Link>
	{:else if look === 'framed'}
		<FramedLink href="{base}{href}">{label}</FramedLink>
	{:else}
	<Button variant={look === 'secondary' ? 'secondary' : 'primary'} {icon} onclick={() => go({ label, href })}>{label}</Button>
	{/if}
{/if}
