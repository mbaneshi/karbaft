<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { getEntity } from '$lib/api/entities';
	import { toasts } from '$lib/components';
	import { rowTitle } from '$lib/entityTitle';
	import { ENTITIES } from '$lib/messages/entities';
	import RecordPanel from '$lib/RecordPanel.svelte';
	import type { EntityInfo } from '$lib/types';
	import type { RecordsSource } from './reads';
	import { useRecordRules } from './recordRules';
	import { useScreen } from './screenState.svelte';

	/** `record-view`: one record of a screen document, over `entities.row`. */
	let {
		type,
		info,
		row,
		locked,
		keep
	}: { type: string; info: EntityInfo; row?: RecordsSource['row']; locked?: boolean; keep?: boolean } = $props();

	// What is stored, as last read or saved; `loaded` remounts the panel over a fresh read.
	let stored = $derived(row);
	let loaded = $state(0);
	const screen = useScreen();
	const rules = useRecordRules();
	const worded = $derived(rules.worded?.(info) ?? info);
	/** The form as it stands, for what a route draws above it. */
	let typed = $state<Record<string, unknown>>();
	let panel = $state<ReturnType<typeof RecordPanel>>();

	/** A record's page stands one step under its list, unless the route says otherwise. */
	const list = () => void goto(rules.list ? `${base}${rules.list}` : page.url.pathname.replace(/\/[^/]+\/?$/, ''));

	async function reload() {
		if (!row) return;
		const e = await getEntity(type, row.id);
		stored = { id: e.id, version: e.version, value: e.data };
		screen.saved = { id: e.id, version: e.version, value: e.data };
		loaded++;
	}
</script>

{#snippet above()}
	{@render rules.above?.({
		draft: typed ?? stored?.value ?? {},
		saved: stored?.value ?? {},
		isNew: !stored,
		save: (patch) => void panel?.saveWith(patch)
	})}
{/snippet}

{#key loaded}
	<RecordPanel
		bind:this={panel}
		{type}
		info={worded}
		prepare={rules.prepare && ((d) => rules.prepare!(d, stored?.value))}
		folded={rules.folded?.filter((f) => info.schema.properties?.[f])}
		foldedLabel={rules.foldedLabel}
		onchange={(d) => (typed = d)}
		above={rules.above ? above : undefined}
		{locked}
		{keep}
		id={stored?.id}
		saved={stored?.value ?? {}}
		version={stored?.version ?? 0}
		title={rowTitle(info, stored?.value ?? {}) ?? info.label}
		onsaved={(r) => {
			if (!stored && rules.created?.({ id: r.id, data: r.data })) return;
			toasts.show(stored ? ENTITIES.saved : ENTITIES.created, 'success');
			if (!stored) return list();
			stored = { id: r.id, version: r.version, value: r.data };
			screen.saved = { id: r.id, version: r.version, value: r.data };
			// The server may rewrite its own fields on a save.
			if (Object.values(info.schema.properties ?? {}).some((f) => f.readOnly)) void reload();
		}}
		ondeleted={() => {
			toasts.show(ENTITIES.deleted, 'success');
			list();
		}}
		oncancel={list}
		onreload={reload}
	/>
{/key}
