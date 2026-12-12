<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { createEntity, deleteEntity, getEntity, listEntities, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { EntityForm, type CommandRunner, type EntityDescription } from '$lib/components/patterns';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import Revisions from '$lib/Revisions.svelte';
	import type { EntityInfo, Revision } from '$lib/types';
	import { withSiteHints } from '../../../appointments/logic';

	/**
	 * One entity's editor on the kit: the EntityForm pattern over the
	 * entity's JSON schema (block editor and markdown fields included), the
	 * kit's error summary and field errors, save and delete with a
	 * confirmation dialog, and the version history with restore.
	 */
	let info = $state<EntityInfo | null>(null);
	let saved = $state<Record<string, unknown>>({});
	let draftStart = $state<Record<string, unknown>>({});
	let version = $state(0);
	let failure = $state('');
	let history = $state<Revision[]>([]);
	let restored = $state(false);
	let formKey = $state(0);

	const type = $derived(page.params.type ?? '');
	const id = $derived(page.params.id ?? '');
	const isNew = $derived(id === 'new');
	const listHref = $derived(`${base}/e/${type}`);

	async function load() {
		failure = '';
		restored = false;
		history = [];
		info = null;
		try {
			const mods = (await modules()).filter((m) => m.enabled);
			let found = mods.flatMap((m) => m.entities).find((e) => e.type === type) ?? null;
			if (found && (type === 'service' || type === 'provider') && mods.some((m) => m.id === 'appointments' && m.entities.includes(found!))) {
				// Under each empty override, what it inherits from the site's switches.
				const site = await listEntities('booking_settings', { limit: 1 }).then((r) => r.items[0]?.data ?? {}, () => ({}));
				found = { ...found, schema: withSiteHints(found.schema, site) };
			}
			if (!found) {
				failure = ENTITIES.notFound;
				return;
			}
			if (isNew) {
				saved = {};
				version = 0;
			} else {
				const row = await getEntity(type, id);
				saved = row.data;
				version = row.version;
				void loadHistory();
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
		void type;
		void id;
		load();
	});

	const entity = $derived<EntityDescription | null>(
		info
			? {
					label: info.label,
					labelPlural: info.label_plural,
					columns: [],
					schema: info.schema,
					commands: { create: 'create', update: 'update', delete: 'delete' }
				}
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
			await goto(listHref);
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
		if (isNew) return ENTITIES.newTitle(info.label);
		const v = saved[info.title_field];
		return typeof v === 'string' && v ? v : info.label;
	});
	const hasPublished = $derived(info?.schema?.properties?.published?.type === 'boolean');
</script>

{#if failure}
	<PageHeader title={info?.label ?? ENTITIES.notFound} />
	<ErrorPanel message={failure} onretry={load} />
{:else if !info || !entity}
	<Skeleton lines={8} />
{:else}
	<PageHeader {title} description={isNew ? undefined : info.label}>
		{#snippet actions()}
			{#if hasPublished && !isNew}
				{#if saved.published === true}<Badge tone="success">{ENTITIES.published}</Badge>{:else}<Badge>{ENTITIES.draft}</Badge>{/if}
			{/if}
			<Link href={listHref}>{ENTITIES.back(info!.label_plural)}</Link>
		{/snippet}
	</PageHeader>

	<div class="layout">
		<section class="card form">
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
		{#if !isNew}
			<Revisions revisions={history} onrestore={restore} />
		{/if}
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
