<script lang="ts">
	import type { Snippet } from 'svelte';
	import Badge from '$lib/components/Badge.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { rowTitle } from '$lib/entityTitle';
	import type { EntityInfo } from '$lib/types';
	import { useRecordRules } from './recordRules';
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
		badge,
		children
	}: {
		title: string;
		description?: string;
		/** The row is being read: an empty place, never one name and then another. */
		pending?: boolean;
		record?: Pick<EntityInfo, 'title_field' | 'schema'> & { id: string; version: number; value: Record<string, unknown> };
		/** A yes/no field of the record with two words: the word is shown beside the actions. */
		badge?: string;
		children?: Snippet;
	} = $props();
	const screen = useScreen();
	const rules = useRecordRules();

	/** What a form saved here, unless the row has since been read newer than that. */
	const newer = (r: NonNullable<typeof record>) =>
		screen.saved?.id === r.id && screen.saved.version >= r.version ? screen.saved.value : r.value;

	// A link's title would be an id here: the words stand for it.
	const name = $derived(
		record && !record.schema.properties?.[record.title_field]?.['x-ref']
			? rowTitle(record as unknown as EntityInfo, newer(record))
			: null
	);

	const state = $derived.by(() => {
		const field = badge ? record?.schema.properties?.[badge] : undefined;
		const words = field?.type === 'boolean' ? field['x-labels'] : undefined;
		const value = record && badge ? newer(record)[badge] : undefined;
		if (!words || typeof value !== 'boolean') return null;
		// Green says «good» for publishing alone; another field's yes may be bad news.
		return { tone: value && badge === 'published' ? ('success' as const) : undefined, word: words[value ? 0 : 1] };
	});
	const shut = $derived(screen.off || screen.denied);

	$effect(() => {
		screenTitle.name = name ?? undefined;
		return () => (screenTitle.name = undefined);
	});
</script>

{#snippet actions()}
	{#if state}<Badge tone={state.tone}>{state.word}</Badge>{/if}
	{@render children?.()}
{/snippet}

<PageHeader
	title={name ?? (shut ? title : (rules.newName ?? title))}
	{pending}
	description={shut ? undefined : description}
	actions={shut || (pending && badge) || (!children && !state) ? undefined : actions}
/>
