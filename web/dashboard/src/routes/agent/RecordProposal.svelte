<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, getEntity, updateEntity } from '$lib/api/entities';
	import type { InboxItem } from '$lib/api/inbox';
	import { Button, Link } from '$lib/components';
	import { EntityForm, type CommandRunner } from '$lib/components/patterns';
	import { problemMessage } from '$lib/messages';
	import { AGENT } from '$lib/messages/agent';
	import { orderedFields } from '$lib/schemaFields';
	import type { EntityInfo } from '$lib/types';
	import { describeRecord } from '../daftar/describe';
	import { askedBy, blockedReason, canApprove, decide, isRefusal, previewOf } from '../inbox/logic';
	import { INBOX } from '../inbox/messages';
	import PlainText from '../inbox/PlainText.svelte';
	import Preview from '../inbox/Preview.svelte';

	/**
	 * One proposed record (a new product, a changed question) under the reply
	 * that filed it: what approving would change, then approve or refuse. It is
	 * the inbox's own item and its own call, so the server decides as it does
	 * there; there is no «approve all». After a decision the card stays and
	 * says what happened; what was proposed stays readable.
	 *
	 * «ویرایش» opens the record's own form with what was proposed. Saving there
	 * is the person's own write (the record page's call, their permission, the
	 * version the proposal was made against), and the old proposal is then
	 * rejected.
	 */
	let {
		item,
		kind,
		labels = {},
		titleField = '',
		info,
		mayWrite = false,
		off = new Set()
	}: {
		item: InboxItem;
		/** The record type's own label («محصول»). */
		kind?: string;
		labels?: Record<string, string>;
		titleField?: string;
		/** The record type as the server describes it. */
		info?: EntityInfo;
		/** The person holds `<type>:write`. */
		mayWrite?: boolean;
		/** Modules that are off, and their record types. */
		off?: ReadonlySet<string>;
	} = $props();

	let outcome = $state<'approved' | 'rejected' | 'saved' | 'savedOldWaits' | null>(null);
	/** The open form: the values it starts from and the version they are of. */
	let editing = $state<{ value: Record<string, unknown>; version?: number; current: boolean; key: number } | null>(null);
	let made = $state<string | null>(null);
	let failure = $state('');
	let busy = $state(false);

	const preview = $derived(previewOf(item));
	const blocked = $derived(blockedReason(item, off));
	const asker = $derived(askedBy(item));
	const title = $derived.by(() => {
		const t = preview.kind === 'changes' ? preview.record[titleField] : undefined;
		return typeof t === 'string' ? t : '';
	});
	/** Where the record can be seen once approved: none for a deleted one. */
	const href = $derived(
		preview.kind === 'changes' && preview.verb !== 'delete' && made ? `${base}/e/${preview.type}/${made}` : null
	);

	/**
	 * What the form would start from. Only for a create or an update of a type
	 * the server described, by a person who may write it, and only when every
	 * proposed value has a field on screen: nothing is saved unseen.
	 */
	const offered = $derived.by(() => {
		if (!info || !mayWrite || preview.kind !== 'changes' || preview.type !== info.type) return null;
		if (preview.verb !== 'create' && preview.verb !== 'update') return null;
		const input = item.detail?.input as { data?: Record<string, unknown>; version?: number } | undefined;
		if (!input?.data || (preview.verb === 'update' && (!preview.id || typeof input.version !== 'number'))) return null;
		const shown = new Set(orderedFields(info.schema).map(([name]) => name));
		if (Object.keys(input.data).some((name) => !shown.has(name))) return null;
		return { value: input.data, version: input.version };
	});
	/** The fields the proposal leaves as they are go into the folded list. */
	const folded = $derived.by(() => {
		if (!info || preview.kind !== 'changes') return [];
		const changed = new Set(preview.changes.map((c) => c.field));
		return orderedFields(info.schema)
			.map(([name]) => name)
			.filter((name) => !changed.has(name));
	});
	const entity = $derived(
		info && preview.kind === 'changes'
			? { ...describeRecord(info), commands: preview.verb === 'create' ? { create: 'create' } : { update: 'update' } }
			: null
	);

	const save: CommandRunner = async (name, input) => {
		const i = input as { data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(info!.type, i.data ?? {});
		return updateEntity(info!.type, (preview as { id: string }).id, i.data ?? {}, i.version!);
	};

	function edit() {
		failure = '';
		editing = { ...offered!, current: false, key: 0 };
	}

	/** After a version conflict: the record as it is now, never written over. */
	async function reload() {
		try {
			const row = await getEntity(info!.type, (preview as { id: string }).id);
			editing = { value: row.data, version: row.version, current: true, key: (editing?.key ?? 0) + 1 };
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	async function saved(r: { id: string }) {
		made = r.id;
		editing = null;
		busy = true;
		// Saved as the person's own write; the proposal it replaces must not stay approvable.
		let gone = false;
		if (item.reject) {
			try {
				gone = !isRefusal(await decide(item, false));
			} catch {
				gone = false;
			}
		}
		outcome = gone ? 'saved' : 'savedOldWaits';
		busy = false;
	}

	async function run(approve: boolean) {
		if (busy) return;
		busy = true;
		failure = '';
		try {
			const answer = await decide(item, approve);
			if (isRefusal(answer)) failure = INBOX.notDoneHere;
			else {
				const result = (answer as { result?: { id?: unknown } } | undefined)?.result;
				made = typeof result?.id === 'string' ? result.id : preview.kind === 'changes' ? preview.id : null;
				outcome = approve ? 'approved' : 'rejected';
			}
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<article class="record" aria-label={item.summary}>
	<p class="summary" dir="auto"><PlainText text={item.summary} /></p>
	{#if asker}<p class="note" data-testid="asked-by">{INBOX.askedBy}: {asker}</p>{/if}
	<!-- The open form shows the same values; after a conflict the proposal's own are worth seeing again. -->
	{#if preview.kind === 'changes' && (!editing || editing.current)}
		<Preview
			changes={preview.changes}
			{labels}
			kind={kind ?? ''}
			{title}
			id={preview.id}
			deleting={preview.verb === 'delete'}
			comparable={preview.comparable}
		/>
	{:else if preview.kind === 'unavailable'}
		<p class="note">{INBOX.previewUnavailable}</p>
	{/if}
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	{#if outcome === 'approved'}
		<p class="ok" role="status">
			{kind ? `${kind}: ` : ''}{AGENT.recorded}
			{#if href}<Link {href}>{AGENT.seeRecord}</Link>{/if}
		</p>
	{:else if outcome === 'rejected'}
		<p class="note" role="status">{AGENT.refused}</p>
	{:else if outcome}
		<p class="ok" role="status">
			{AGENT.savedEdit}
			{#if href}<Link {href}>{AGENT.seeRecord}</Link>{/if}
		</p>
		{#if outcome === 'savedOldWaits'}
			<p class="note">{AGENT.oldWaits} <Link href="{base}/inbox">{INBOX.title}</Link></p>
		{/if}
	{:else if editing && entity}
		{#if editing.current}<p class="note" role="status">{AGENT.recordChanged}</p>{/if}
		{#key editing.key}
			<EntityForm
				{entity}
				id={preview.kind === 'changes' && preview.verb === 'update' ? (preview.id ?? undefined) : undefined}
				version={editing.version}
				value={editing.value}
				unsaved={!editing.current}
				{folded}
				foldedLabel={AGENT.otherFields}
				run={save}
				idPrefix="rp-{item.id}-"
				autofocus
				onsaved={saved}
				oncancel={() => (editing = null)}
				onreload={preview.kind === 'changes' && preview.verb === 'update' ? reload : undefined}
			/>
		{/key}
	{:else}
		{#if !canApprove(item)}<p class="note">{AGENT.whoApproves}</p>{/if}
		{#if blocked && canApprove(item)}<p class="error" id="rp-{item.id}-blocked">{INBOX.blocked[blocked]}</p>{/if}
		{#if canApprove(item) || offered}
			<div class="actions">
				{#if canApprove(item)}<Button
						variant="primary"
						disabled={busy || !!blocked}
						aria-describedby={blocked ? `rp-${item.id}-blocked` : undefined}
						onclick={() => run(true)}>{INBOX.approve}</Button
					>{/if}
				{#if offered}<Button disabled={busy} onclick={edit}>{AGENT.editRecord}</Button>{/if}
				{#if canApprove(item)}<Button variant="quiet" disabled={busy} onclick={() => run(false)}>{INBOX.reject}</Button>{/if}
			</div>
		{/if}
	{/if}
</article>

<style>
	.record {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		overflow-wrap: anywhere;
		min-inline-size: 0;
	}
	p {
		margin: 0;
	}
	.summary {
		font-weight: 700;
	}
	.note {
		color: var(--color-text-muted);
	}
	.ok {
		color: var(--color-state-success);
	}
	.error {
		color: var(--color-state-danger);
	}
	/* Inside the conversation the form's buttons stay in place: the message line is what sticks. */
	.record :global(.entity-form .actions) {
		position: static;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
