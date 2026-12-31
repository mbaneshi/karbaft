<script lang="ts">
	import type { Snippet } from 'svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { useScreen } from './screenState.svelte';

	/** The page's head from a document: title, one line, and the actions it holds. */
	let { title, description, children }: { title: string; description?: string; children?: Snippet } = $props();
	const screen = useScreen();
</script>

<PageHeader {title} description={screen.off || screen.denied ? undefined : description} actions={screen.off || screen.denied ? undefined : children} />
