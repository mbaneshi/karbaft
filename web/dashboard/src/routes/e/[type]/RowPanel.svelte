<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { createEntity, deleteEntity, getEntity, updateEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { problemMessage } from '$lib/messages';
	import { may, mayDelete } from '$lib/session.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import type { EntityInfo } from '$lib/types';
	import Button from '$lib/components/Button.svelte';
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
		dirty = asking = false;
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

	/** Typed and not saved: closing or leaving asks first. */
	let dirty = $state(false);
	let asking = $state(false);
	/** Where to go once the owner agrees to leave; `null` is just closing. */
	let next: string | null = null;
	const full = $derived(`${base}/e/${info.type}/${encodeURIComponent(id)}`);

	function leave(to: string | null) {
		onclose();
		if (to) void goto(to);
	}
	function close(to: string | null = null) {
		if (!dirty) return leave(to);
		next = to;
		asking = true;
	}

	const title = $derived(String(row?.data[info.title_field] ?? info.label));
</script>

<Sheet bind:open={() => true, (v) => !v && close()} {title}>
	<p>
		<Link
			href={full}
			onclick={(e: MouseEvent) => {
				if (!dirty) return;
				e.preventDefault();
				close(full);
			}}>{ENTITIES.openFull}</Link
		>
	</p>
	{#if asking}
		<div role="alert">
			<p>{ENTITIES.unsaved}</p>
			<Button variant="primary" onclick={() => (asking = false)}>{ENTITIES.keepEditing}</Button>
			<Button variant="quiet" onclick={() => leave(next)}>{ENTITIES.discard}</Button>
		</div>
	{/if}
	{#if failure}
		<ErrorPanel message={failure} onretry={load} />
	{:else if !row}
		<Skeleton lines={6} />
	{:else}
		<div oninput={() => (dirty = true)} onchange={() => (dirty = true)}>
			<EntityForm
				entity={{ label: info.label, labelPlural: info.label_plural, columns: [], schema: info.schema, commands: may(`${info.type}:write`) ? { create: 'create', update: 'update', ...(mayDelete(info.type) ? { delete: 'delete' } : {}) } : {} }}
				{id}
				version={row.version}
				value={row.data}
				title={String(row.data[info.title_field] ?? '')}
				{run}
				onreload={load}
				onsaved={() => done(ENTITIES.saved)}
				ondeleted={() => done(ENTITIES.deleted)}
			/>
		</div>
	{/if}
</Sheet>
