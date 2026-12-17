<script lang="ts">
	import { base } from '$app/paths';
	import { createEntity, deleteEntity, getEntity, updateEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import type { EntityInfo } from '$lib/types';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Link from '$lib/components/Link.svelte';
	import Sheet from '$lib/components/Sheet.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { toasts } from '$lib/components/toast.svelte';
	import EntityForm from '$lib/components/patterns/EntityForm.svelte';
	import type { CommandRunner } from '$lib/components/patterns/types';

	/** One row edited beside its list, with a link to the full editor. */
	let { info, id, onclose, onsaved }: { info: EntityInfo; id: string; onclose: () => void; onsaved: () => void } = $props();

	let row = $state<{ data: Record<string, unknown>; version: number } | null>(null);
	let failure = $state('');

	async function load() {
		failure = '';
		row = null;
		try {
			row = await getEntity(info.type, id);
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	$effect(() => {
		void load();
	});

	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(info.type, i.data ?? {});
		if (name === 'update') return updateEntity(info.type, i.id!, i.data ?? {}, i.version!);
		await deleteEntity(info.type, i.id!, i.version!);
		return {};
	};

	function done(message: string) {
		toasts.show(message, 'success');
		onsaved();
		onclose();
	}

	const title = $derived(String(row?.data[info.title_field] ?? info.label));
</script>

<Sheet bind:open={() => true, (v) => !v && onclose()} {title}>
	<p><Link href="{base}/e/{info.type}/{encodeURIComponent(id)}">{ENTITIES.openFull}</Link></p>
	{#if failure}
		<ErrorPanel message={failure} onretry={load} />
	{:else if !row}
		<Skeleton lines={6} />
	{:else}
		<EntityForm
			entity={{ label: info.label, labelPlural: info.label_plural, columns: [], schema: info.schema, commands: { create: 'create', update: 'update', delete: 'delete' } }}
			{id}
			version={row.version}
			value={row.data}
			title={String(row.data[info.title_field] ?? '')}
			{run}
			onsaved={() => done(ENTITIES.saved)}
			ondeleted={() => done(ENTITIES.deleted)}
		/>
	{/if}
</Sheet>
