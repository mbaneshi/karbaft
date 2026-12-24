<script lang="ts">
	import RecordView from '$lib/RecordView.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { createEntity, deleteEntity, getEntity, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, EmptyState, ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { EntityForm, type CommandRunner, type EntityDescription } from '$lib/components/patterns';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import Revisions from '$lib/Revisions.svelte';
	import type { EntityInfo, Revision } from '$lib/types';
	import { shopInfo } from './data';
	import { SHOP } from './messages';

	/**
	 * One shop record in its generated form: the EntityForm pattern over the
	 * type's own schema (the same form the generic record screen draws, photo
	 * upload and list ordering included), saved through the entity's commands,
	 * with the version history beside it. Only where it leads back to differs:
	 * the shop's own list.
	 */
	let {
		type,
		id,
		list,
		listLabel,
		heading,
		description,
		preset,
		keep = false,
		oncreated,
		onrow
	}: {
		type: string;
		id: string;
		list: string;
		listLabel: string;
		/** The page's title and line, for a row that has no name of its own. */
		heading?: string;
		description?: string;
		/** What a new row starts with: fields the form does not show. */
		preset?: Record<string, unknown>;
		/** The row is never deleted from here. */
		keep?: boolean;
		/** Instead of going back to the list after a new row is saved. */
		oncreated?: () => void;
		/** Told the row as it is stored, when read and after a save. */
		onrow?: (data: Record<string, unknown>) => void;
	} = $props();

	let info = $state<EntityInfo | null>(null);
	let off = $state(false);
	let saved = $state<Record<string, unknown>>({});
	let draftStart = $state<Record<string, unknown>>({});
	let version = $state(0);
	let failure = $state('');
	let history = $state<Revision[]>([]);
	let restored = $state(false);
	let formKey = $state(0);

	const readOnly = useReadOnly();
	const isNew = $derived(id === 'new');
	const listHref = $derived(`${base}${list}`);

	async function load() {
		failure = '';
		restored = false;
		history = [];
		info = null;
		try {
			const found = (await shopInfo())?.[type] ?? null;
			if (!found) {
				off = true;
				return;
			}
			if (isNew) {
				saved = { ...preset };
				version = 0;
			} else {
				const row = await getEntity(type, id);
				saved = row.data;
				version = row.version;
				if (!readOnly()) void loadHistory();
			}
			draftStart = saved;
			formKey++;
			info = found;
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	/** The history panel is a convenience: a failure here must not hide the form. */
	async function loadHistory() {
		try {
			history = (await fetchRevisions(type, id)) ?? [];
		} catch {
			history = [];
		}
	}

	$effect(() => {
		if (info) onrow?.(saved);
	});

	$effect(() => {
		void type;
		void id;
		void load();
	});

	const entity = $derived<EntityDescription | null>(
		info
			? { label: info.label, labelPlural: info.label_plural, columns: [], schema: info.schema, commands: { create: 'create', update: 'update', ...(keep ? {} : { delete: 'delete' }) } }
			: null
	);

	/** The form's commands, through the entity's REST routes (which run the same commands on the server). */
	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(type, i.data ?? {});
		if (name === 'update') return updateEntity(type, i.id!, i.data ?? {}, i.version!);
		await deleteEntity(type, i.id!, i.version!);
		return {};
	};

	async function onsaved(r: { id: string; version: number; data: Record<string, unknown> }) {
		if (isNew) {
			toasts.show(ENTITIES.created, 'success');
			if (oncreated) oncreated();
			else await goto(listHref);
			return;
		}
		version = r.version;
		saved = r.data;
		restored = false;
		toasts.show(ENTITIES.saved, 'success');
		void loadHistory();
	}

	async function ondeleted() {
		toasts.show(ENTITIES.deleted, 'success');
		await goto(listHref);
	}

	/** Loads a revision into the form, unsaved; the version check still applies on save. */
	function restore(data: Record<string, unknown>) {
		draftStart = structuredClone($state.snapshot(data));
		restored = true;
		formKey++;
	}

	const title = $derived.by(() => {
		if (!info) return '';
		if (heading) return heading;
		if (isNew) return SHOP.newTitle[type] ?? ENTITIES.newTitle(info.label);
		const v = saved[info.title_field];
		return typeof v === 'string' && v ? v : info.label;
	});
	const hasPublished = $derived(info?.schema?.properties?.published?.type === 'boolean');
</script>

{#if off}
	<PageHeader title={listLabel} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader title={info?.label ?? listLabel} />
	<ErrorPanel message={failure} onretry={load} />
{:else if !info || !entity}
	<Skeleton lines={8} />
{:else}
	<PageHeader {title} description={description ?? (isNew ? undefined : info.label)}>
		{#snippet actions()}
			{#if hasPublished && !isNew}
				{#if saved.published === true}<Badge tone="success">{ENTITIES.published}</Badge>{:else}<Badge>{ENTITIES.draft}</Badge>{/if}
			{/if}
			<Link href={listHref}>{SHOP.back(listLabel)}</Link>
		{/snippet}
	</PageHeader>

	{#if readOnly()}
		{#if !isNew}<RecordView {info} data={saved} />{/if}
	{:else}
	<div class="layout">
		<section class="card">
			{#if restored}<p class="notice" role="status">{ENTITIES.restoredNotice}</p>{/if}
			{#key formKey}
				<EntityForm
					{entity}
					id={isNew ? undefined : id}
					{version}
					value={draftStart}
					{title}
					{run}
					idPrefix=""
					{onsaved}
					{ondeleted}
					oncancel={() => goto(listHref)}
					onreload={load}
				/>
			{/key}
		</section>
		{#if !isNew}<Revisions revisions={history} onrestore={restore} />{/if}
	</div>
	{/if}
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
