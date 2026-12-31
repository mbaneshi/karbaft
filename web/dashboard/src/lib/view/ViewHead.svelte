<script lang="ts">
	import type { Snippet } from 'svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { rowTitle } from '$lib/entityTitle';
	import type { EntityInfo } from '$lib/types';
	import { screenTitle, useScreen } from './screenState.svelte';

	/**
	 * The page's head from a document: title, one line, and the actions it
	 * holds. Over a row the record's own title replaces the words; they stay
	 * where there is no row or it has no title.
	 */
	let {
		title,
		description,
		pending = false,
		record,
		children
	}: {
		title: string;
		description?: string;
		/** The row is being read: an empty place, never one name and then another. */
		pending?: boolean;
		record?: Pick<EntityInfo, 'title_field' | 'schema'> & { id: string; value: Record<string, unknown> };
		children?: Snippet;
	} = $props();
	const screen = useScreen();

	// A link's title would be an id here: the words stand for it.
	const name = $derived(
		record && !record.schema.properties?.[record.title_field]?.['x-ref']
			? rowTitle(record as unknown as EntityInfo, screen.saved?.id === record.id ? screen.saved.value : record.value)
			: null
	);

	$effect(() => {
		screenTitle.name = name ?? undefined;
		return () => (screenTitle.name = undefined);
	});
</script>

<PageHeader title={name ?? title} {pending} description={screen.off || screen.denied ? undefined : description} actions={screen.off || screen.denied ? undefined : children} />
