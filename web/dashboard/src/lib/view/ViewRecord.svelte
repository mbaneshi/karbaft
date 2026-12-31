<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { getEntity } from '$lib/api/entities';
	import { toasts } from '$lib/components';
	import { ENTITIES } from '$lib/messages/entities';
	import RecordPanel from '$lib/RecordPanel.svelte';
	import type { EntityInfo } from '$lib/types';
	import type { RecordsSource } from './reads';

	/** `record-view`: one record of a screen document, over `entities.row`. */
	let { type, info, row }: { type: string; info: EntityInfo; row?: RecordsSource['row'] } = $props();

	// What is stored, as last read or saved; `loaded` remounts the panel over a fresh read.
	let stored = $derived(row);
	let loaded = $state(0);

	/** A record's page stands one step under its list. */
	const list = () => void goto(page.url.pathname.replace(/\/[^/]+\/?$/, ''));

	async function reload() {
		if (!row) return;
		const e = await getEntity(type, row.id);
		stored = { id: e.id, version: e.version, value: e.data };
		loaded++;
	}
</script>

{#key loaded}
	<RecordPanel
		{type}
		{info}
		id={stored?.id}
		saved={stored?.value ?? {}}
		version={stored?.version ?? 0}
		title={String(stored?.value[info.title_field] ?? '') || info.label}
		onsaved={(r) => {
			toasts.show(stored ? ENTITIES.saved : ENTITIES.created, 'success');
			if (stored) stored = { id: r.id, version: r.version, value: r.data };
			else list();
		}}
		ondeleted={() => {
			toasts.show(ENTITIES.deleted, 'success');
			list();
		}}
		oncancel={list}
		onreload={reload}
	/>
{/key}
