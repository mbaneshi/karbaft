<script lang="ts">
	import { base } from '$app/paths';
	import Button from '$lib/components/Button.svelte';
	import Link from '$lib/components/Link.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { go, offered, type Action } from './actions';
	import { useScreen } from './screenState.svelte';

	/** A button of the page's head: it goes to a page of this dashboard, or asks a view of this screen. */
	let { label, href, asks, may, icon, look }: Action = $props();
	const readOnly = useReadOnly();
	const screen = useScreen();
	const answer = $derived(asks ? screen.answers.get(asks) : undefined);
</script>

{#if offered({ label, href, may }, readOnly())}
	{#if asks}
		<!-- Run inside the click itself: a browser opens a file chooser nowhere else. -->
		<Button variant={look === 'secondary' ? 'secondary' : 'primary'} {icon} loading={answer?.busy} disabled={answer?.off} onclick={() => answer?.run()}>{label}</Button>
	{:else if look === 'link'}
		<Link href="{base}{href}">{label}</Link>
	{:else}
	<Button variant={look === 'secondary' ? 'secondary' : 'primary'} {icon} onclick={() => go({ label, href })}>{label}</Button>
	{/if}
{/if}
