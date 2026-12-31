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
		record?: Pick<EntityInfo, 'title_field' | 'schema'> & { id: string; version: number; value: Record<string, unknown> };
		children?: Snippet;
	} = $props();
	const screen = useScreen();

	/** What a form saved here, unless the row has since been read newer than that. */
	const newer = (r: NonNullable<typeof record>) =>
		screen.saved?.id === r.id && screen.saved.version >= r.version ? screen.saved.value : r.value;

	// A link's title would be an id here: the words stand for it.
	const name = $derived(
		record && !record.schema.properties?.[record.title_field]?.['x-ref']
			? rowTitle(record as unknown as EntityInfo, newer(record))
			: null
	);

	$effect(() => {
		screenTitle.name = name ?? undefined;
		return () => (screenTitle.name = undefined);
	});
</script>

<PageHeader title={name ?? title} {pending} description={screen.off || screen.denied ? undefined : description} actions={screen.off || screen.denied ? undefined : children} />
