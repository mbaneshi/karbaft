<script lang="ts">
	import type { Snippet } from 'svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';

	/** The page's head from a document: title, one line, and the actions it holds. */
	let { title, description, children }: { title: string; description?: string; children?: Snippet } = $props();
</script>

<PageHeader {title} {description} actions={children} />
