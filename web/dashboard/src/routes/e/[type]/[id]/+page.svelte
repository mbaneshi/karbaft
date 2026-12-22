<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { createEntity, deleteEntity, getEntity, listEntities, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { runCommand } from '$lib/api/commands';
	import { setContext } from 'svelte';
	import { PAGE_JOURNAL, PageJournal, asFormProblem, pageChange, withSectionIds, type Doc } from '$lib/pageOps';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { EntityForm, type CommandRunner, type EntityDescription } from '$lib/components/patterns';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import Revisions from '$lib/Revisions.svelte';
	import DocHistory from '$lib/DocHistory.svelte';
	import type { EntityInfo, Revision } from '$lib/types';
	import { withSiteHints } from '$lib/switchHints';
	import Button from '$lib/components/Button.svelte';
	import Sheet from '$lib/components/Sheet.svelte';
	import { PAGE_PREVIEW } from '$lib/messages/pagePreview';
	import { PAGE_CONVERSATION, PAGE_EXAMPLES } from '$lib/messages/pageConversation';
	import { changeset as getChangeset } from '$lib/api/agent';
	import { Conversation } from '$lib/components/patterns';
	import type { ChangesetView } from '$lib/types';
	import { PIECE_ACTIONS, type PieceActions } from '$lib/widgets/outline';
	import { describeRecord } from '../../../daftar/describe';
	import LeadNotes from './LeadNotes.svelte';
	import PagePreview from './PagePreview.svelte';
	import ProposalPreview from './ProposalPreview.svelte';

	/**
	 * One entity's editor on the kit: the EntityForm pattern over the
	 * entity's JSON schema (block editor and markdown fields included), the
	 * kit's error summary and field errors, save and delete with a
	 * confirmation dialog, and the version history with restore.
	 *
	 * A saved page has two ways in (spec 2026-12-20-conversation-first-editor-design.md):
	 * «گفت‌وگو» first, the assistant with this page as its context, and «فرم»
	 * second. A turn that proposes a change shows that changeset's preview where
	 * the draft preview was, with approve and reject beside it; after approval
	 * the form and the preview reload from the saved page.
	 */
	let info = $state<EntityInfo | null>(null);
	let saved = $state<Record<string, unknown>>({});
	let draftStart = $state<Record<string, unknown>>({});
	let version = $state(0);
	let failure = $state('');
	let history = $state<Revision[]>([]);
	let restored = $state(false);
	let formKey = $state(0);
	/** The outline's wraps and unwraps of saved blocks, sent first on save (UI primitives stage 5b-2). */
	const journal = new PageJournal();
	setContext(PAGE_JOURNAL, journal);
	const docOf = (d: Record<string, unknown>) => (d.doc ? withSectionIds(d.doc as Doc) : undefined);

	/** The form as typed, for the live preview of a page. */
	let live = $state<Record<string, unknown> | null>(null);
	/** The form differs from what was saved or loaded: a revert would drop these edits. */
	let liveBase = $state<string | null>(null);
	const formDirty = $derived(restored || (live !== null && liveBase !== null && JSON.stringify(live) !== liveBase));
	let sheet = $state(false);
	/** Which way in is shown; both stay mounted so typing in the form survives a switch. */
	let way = $state<'talk' | 'form'>('talk');
	/** The assistant's pending proposal for this page, shown instead of the draft preview. */
	let proposal = $state<ChangesetView | null>(null);
	const media = typeof matchMedia === 'function' ? matchMedia('(min-width: 64rem)') : null;
	let wide = $state(media?.matches ?? false);
	$effect(() => {
		if (!media) return;
		const on = (e: MediaQueryListEvent) => (wide = e.matches);
		media.addEventListener('change', on);
		return () => media.removeEventListener('change', on);
	});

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
				// A page's sections carry ids, so a save can name what moved.
				saved = type === 'page' && row.data.doc ? { ...row.data, doc: withSectionIds(row.data.doc as Doc) } : row.data;
				version = row.version;
				void loadHistory();
			}
			draftStart = saved;
			journal.reset(docOf(saved));
			formKey++;
			liveBase = null;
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
			? { ...describeRecord(info), commands: { create: 'create', update: 'update', delete: 'delete' } }
			: null
	);

	/** The form's commands, through the entity's REST routes (which run the same commands on the server). */
	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(type, i.data ?? {});
		if (name === 'update' && type === 'page' && !restored) {
			// A page saves as operations; a restored revision is a whole-page write.
			const change = { page_id: i.id, version: i.version, ...pageChange(saved, i.data ?? {}, journal.ops) };
			return runCommand<{ version: number }>('page.change', change).catch((e) => Promise.reject(asFormProblem(e)));
		}
		if (name === 'update') return updateEntity(type, i.id!, i.data ?? {}, i.version!);
		await deleteEntity(type, i.id!, i.version!);
		return {};
	};

	/** The saved page again, without hiding the screen (after an approval). */
	async function reloadSaved() {
		try {
			const row = await getEntity(type, id);
			// As in `load`: a page's sections carry ids, so the next save can name what moved.
			saved = type === 'page' && row.data.doc ? { ...row.data, doc: withSectionIds(row.data.doc as Doc) } : row.data;
			version = row.version;
			draftStart = saved;
			restored = false;
			journal.reset(docOf(saved));
			formKey++;
			liveBase = null;
			void loadHistory();
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	/**
	 * What a piece's card does at once (UI primitives stage 5c-2): detach
	 * saves the page as it stands in the form with the detach last, since only
	 * the server can expand a piece, then reloads; an approved update of every
	 * page reloads too.
	 */
	setContext<PieceActions>(PIECE_ACTIONS, {
		detach: async (blockId: string) => {
			try {
				const change = pageChange(saved, live ?? saved, journal.ops);
				const ops = [...change.ops, { op: 'detach' as const, id: blockId }];
				await runCommand('page.change', { page_id: id, version, ...change, ops });
				toasts.show(ENTITIES.saved, 'success');
				await reloadSaved();
			} catch (e) {
				toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger');
			}
		},
		reload: () => reloadSaved()
	});

	async function onproposal(changesetId: string) {
		proposal = await getChangeset(changesetId);
	}

	async function ondecided(status: 'approved' | 'rejected') {
		proposal = null;
		if (status === 'approved') {
			toasts.show(PAGE_CONVERSATION.approved, 'success');
			await reloadSaved();
		} else toasts.show(PAGE_CONVERSATION.rejected, 'info');
	}

	async function onsaved(r: { id: string; version: number; data: Record<string, unknown> }) {
		if (isNew) {
			toasts.show(ENTITIES.created, 'success');
			await goto(listHref);
			return;
		}
		version = r.version;
		saved = r.data;
		restored = false;
		journal.reset(docOf(saved));
		liveBase = live === null ? null : JSON.stringify(live);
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
		journal.reset(docOf(saved));
		formKey++;
		liveBase = null;
	}

	const title = $derived.by(() => {
		if (!info) return '';
		if (isNew) return ENTITIES.newTitle(info.label);
		const v = saved[info.title_field];
		return typeof v === 'string' && v ? v : info.label;
	});
	/** Only the site's own pages have a live preview. */
	const previewDraft = $derived(
		type === 'page' && live && typeof live.slug === 'string' && live.slug !== ''
			? { slug: String(live.slug), title: String(live.title ?? ''), doc: live.doc ?? { sections: [] } }
			: null
	);
	/** Conversation-first editing: a saved page of the site. */
	const talkable = $derived(type === 'page' && !isNew);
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

	<div class="layout" class:composer={type === 'page' && wide}>
		<section class="card form">
			{#if talkable}
				<div class="ways" role="group" aria-label={PAGE_CONVERSATION.ways}>
					<button type="button" aria-pressed={way === 'talk'} onclick={() => (way = 'talk')}>{PAGE_CONVERSATION.talk}</button>
					<button type="button" aria-pressed={way === 'form'} onclick={() => (way = 'form')}>{PAGE_CONVERSATION.form}</button>
				</div>
				<div class="talk" hidden={way !== 'talk'}>
					<p class="intro">{PAGE_CONVERSATION.intro}</p>
					<Conversation
						idPrefix="page-talk"
						variant="panel"
						storageKey="page.conversation.{id}"
						context={{ type: 'page', id }}
						examples={PAGE_EXAMPLES}
						{onproposal}
					/>
				</div>
			{/if}
			<div class="form-way" hidden={talkable && way !== 'form'}>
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
					onchange={(d) => {
						if (liveBase === null) liveBase = JSON.stringify(d);
						live = d;
					}}
				/>
			{/key}
			</div>
		</section>
		{#if type === 'page' && wide && previewDraft}
			<div class="composer-preview">
				{#if proposal}
					<ProposalPreview changeset={proposal} pageId={id} {ondecided} />
				{:else}
					<PagePreview draft={previewDraft} blocks={info.schema?.properties?.doc?.['x-blocks']} />
				{/if}
				{#if !isNew}{@render historyPanel()}{/if}
			</div>
		{:else if !isNew}
			{#if type === 'lead'}<LeadNotes {id} />{/if}
			{@render historyPanel()}
		{/if}
	</div>
	{#if type === 'page' && !wide && previewDraft}
		<p>
			{#if proposal}
				<Button variant="primary" onclick={() => (sheet = true)}>{PAGE_CONVERSATION.openProposal}</Button>
			{:else}
				<Button onclick={() => (sheet = true)}>{PAGE_PREVIEW.open}</Button>
			{/if}
		</p>
		<Sheet bind:open={sheet} title={proposal ? PAGE_CONVERSATION.proposal : PAGE_PREVIEW.title}>
			{#if proposal}
				<ProposalPreview
					changeset={proposal}
					pageId={id}
					ondecided={(s) => {
						sheet = false;
						void ondecided(s);
					}}
				/>
			{:else}
				<PagePreview draft={previewDraft} blocks={info.schema?.properties?.doc?.['x-blocks']} />
			{/if}
		</Sheet>
	{/if}
{/if}

{#snippet historyPanel()}
	{#if type === 'page'}
		<DocHistory kind="page" {id} head={version} dirty={formDirty} onreverted={() => load()} older={{ revisions: history, onrestore: restore }} />
	{:else}
		<Revisions revisions={history} onrestore={restore} />
	{/if}
{/snippet}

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
		/* The page editor: the form beside the page as it will look. */
		.layout.composer {
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		}
	}
	/* The frame's main column is narrow; the editor with a preview takes the room it needs. */
	:global(main:has(.layout.composer)) {
		max-inline-size: 96rem;
	}
	.composer-preview {
		position: sticky;
		inset-block-start: calc(var(--size-topbar) + 1rem);
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.ways {
		display: flex;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	.ways button {
		min-block-size: var(--size-touch);
		padding-inline: 1rem;
		font: inherit;
		color: inherit;
		background: none;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-pill);
		cursor: pointer;
	}
	.ways button[aria-pressed='true'] {
		background: var(--color-surface-selected);
		border-color: var(--color-text-brand);
		font-weight: 600;
	}
	.ways button:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.talk {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.talk[hidden],
	.form-way[hidden] {
		display: none;
	}
	.intro {
		margin: 0;
		color: var(--color-text-muted);
	}
	.notice {
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-info);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
	}
</style>
