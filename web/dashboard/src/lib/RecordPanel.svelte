<script lang="ts">
	import type { Snippet } from 'svelte';
	import { createEntity, deleteEntity, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { EntityForm, type CommandRunner } from '$lib/components/patterns';
	import { ENTITIES } from '$lib/messages/entities';
	import RecordView from '$lib/RecordView.svelte';
	import Revisions from '$lib/Revisions.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { may, mayDelete } from '$lib/session.svelte';
	import type { EntityInfo, Revision } from '$lib/types';

	/**
	 * One record: its generated form saved through the record routes, the
	 * version history that can put an old one back into the form, and only the
	 * text where it may only be read.
	 */
	let {
		type,
		info,
		id,
		saved,
		version,
		title,
		keep = false,
		locked = false,
		prepare,
		folded,
		foldedLabel,
		onchange,
		onsaved,
		ondeleted,
		oncancel,
		onreload,
		above
	}: {
		type: string;
		info: EntityInfo;
		/** Absent: the form creates. */
		id?: string;
		/** The row as it is stored. */
		saved: Record<string, unknown>;
		version: number;
		title: string;
		/** The row is never deleted from here. */
		keep?: boolean;
		/** The record's own module may only be read, wherever this is drawn. */
		locked?: boolean;
		prepare?: (data: Record<string, unknown>) => Promise<Record<string, unknown>>;
		folded?: string[];
		foldedLabel?: string;
		onchange?: (draft: Record<string, unknown>) => void;
		onsaved?: (r: { id: string; version: number; data: Record<string, unknown> }) => void;
		ondeleted?: () => void;
		oncancel?: () => void;
		onreload?: () => void;
		/** What the page says over the form. */
		above?: Snippet;
	} = $props();

	const pageReadOnly = useReadOnly();
	const readOnly = () => locked || pageReadOnly();
	let form = $state<ReturnType<typeof EntityForm>>();
	let history = $state<Revision[]>([]);
	/** Set by "restore"; until then the form starts from the stored row. */
	let restored = $state<Record<string, unknown> | null>(null);
	let formKey = $state(0);

	/** Saves the form with these values put on. */
	export const saveWith = (patch: Record<string, unknown>) => void form?.saveWith(patch);

	/** The history panel is a convenience: a failure here must not hide the form. */
	async function loadHistory() {
		if (!id || readOnly()) return;
		try {
			history = (await fetchRevisions(type, id)) ?? [];
		} catch {
			history = [];
		}
	}

	$effect(() => {
		void loadHistory();
	});

	const entity = $derived({
		label: info.label,
		labelPlural: info.label_plural,
		columns: [],
		schema: info.schema,
		commands: may(`${type}:write`) ? { create: 'create', update: 'update', ...(keep || !mayDelete(type) ? {} : { delete: 'delete' }) } : {}
	});

	/** The form's commands, through the entity's REST routes (which run the same commands on the server). */
	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(type, i.data ?? {});
		if (name === 'update') return updateEntity(type, i.id!, i.data ?? {}, i.version!);
		await deleteEntity(type, i.id!, i.version!);
		return {};
	};

	/** Loads a revision into the form, unsaved; the version check still applies on save. */
	function restore(data: Record<string, unknown>) {
		restored = structuredClone($state.snapshot(data));
		formKey++;
	}
</script>

{#if readOnly()}
	{#if id}<RecordView {info} data={saved} />{/if}
{:else}
<div class="layout">
	<section class="card">
		{@render above?.()}
		{#if restored}<p class="notice" role="status">{ENTITIES.restoredNotice}</p>{/if}
		{#key formKey}
			<EntityForm
				bind:this={form}
				{entity}
				{prepare}
				{folded}
				{foldedLabel}
				{onchange}
				{id}
				{version}
				value={restored ?? saved}
				{title}
				{run}
				idPrefix=""
				onsaved={(r) => {
					restored = null;
					onsaved?.(r);
					void loadHistory();
				}}
				{ondeleted}
				{oncancel}
				{onreload}
			/>
		{/key}
	</section>
	{#if id && may(`${type}:write`)}<Revisions revisions={history} onrestore={restore} />{/if}
</div>
{/if}

<style>
	.layout {
		display: grid;
		gap: var(--space-gap-section);
		grid-template-columns: minmax(0, 1fr);
		align-items: start;
	}
	@media (min-width: 64rem) {
		.layout {
			grid-template-columns: minmax(0, 1fr) 18rem;
		}
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.notice {
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-info);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
	}
</style>
