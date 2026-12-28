<script lang="ts">
	import { approveChangeset, previewUrl, rejectChangeset } from '$lib/api/agent';
	import { COMMA } from '$lib/i18n';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { AGENT } from '$lib/messages/agent';
	import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
	import { UI } from '$lib/messages/ui';
	import { problemMessage } from '$lib/messages';
	import { Badge, Button, Link, Ltr } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { diffDoc, pageBlocks, withSectionIds } from './pageOps';
	import type { ChangesetChange, ChangesetOp, ChangesetView } from './types';

	/** `previewLink` false: the screen shows the preview itself, so the card does not offer its own. */
	let {
		changeset,
		ondecided,
		previewLink = true,
		onpreview
	}: {
		changeset: ChangesetView;
		ondecided?: (status: string) => void;
		previewLink?: boolean;
		/** Given: a button beside approve and refuse opens the screen's own preview. */
		onpreview?: () => void;
	} = $props();

	let status = $state('');
	let failure = $state('');
	/** The decision being sent; its button shows it and keeps the focus. */
	let sending = $state<'approve' | 'reject' | null>(null);
	let stale = $state(false);

	const current = $derived(status || changeset.status);
	const isStale = $derived(stale || (changeset.stale && current === 'proposed'));

	type Diff = {
		id: string;
		kind: 'added' | 'changed' | 'removed' | 'moved';
		moved: boolean;
		props: { key: string; before: string; after: string }[];
		/** What a block that reads shows, when it changes (UI primitives stage 4a). */
		bind?: { before: string; after: string };
		/** What a block that acts runs, when it changes (UI primitives stage 4b). */
		on?: { before: string; after: string };
		/** A piece instance moved to another version (stage 5c-2). */
		pin?: { before: number; after: number };
		type?: string;
	};

	const show = (v: unknown) => (typeof v === 'string' ? v : JSON.stringify(v ?? ''));
	/** A block's `bind` as the card shows it; none is an empty line. */
	const showBind = (v: unknown) => (v === undefined || v === null ? '' : JSON.stringify(v));
	const bindOf = (before: unknown, after: unknown) =>
		showBind(before) === showBind(after) ? undefined : { before: showBind(before), after: showBind(after) };

	/** Added, changed, moved and removed blocks; a move is one the page's operations would make. */
	function diff(c: ChangesetChange): Diff[] {
		const before = pageBlocks(c.before?.doc);
		const moves = c.before ? diffDoc(withSectionIds(c.before.doc), withSectionIds(c.after.doc)) : [];
		const moved = new Set(moves.flatMap((o) => (o.op === 'move' ? [o.id] : [])));
		const out: Diff[] = [];
		const after = pageBlocks(c.after.doc);
		for (const b of after.values()) {
			const old = before.get(b.id);
			if (!old) {
				out.push({
					id: b.id,
					kind: 'added',
					moved: false,
					props: Object.entries(b.props).map(([key, v]) => ({ key, before: '', after: show(v) })),
					bind: bindOf(undefined, b.bind),
					on: bindOf(undefined, b.on)
				});
				continue;
			}
			const keys = new Set([...Object.keys(old.props), ...Object.keys(b.props)]);
			const props = [...keys]
				.filter((k) => JSON.stringify(old.props[k]) !== JSON.stringify(b.props[k]))
				.map((key) => ({ key, before: show(old.props[key]), after: show(b.props[key]) }));
			const isMoved = moved.has(b.id);
			const bind = bindOf(old.bind, b.bind);
			const on = bindOf(old.on, b.on);
			const pin = old.version !== undefined && b.version !== undefined && old.version !== b.version ? { before: old.version, after: b.version } : undefined;
			const changed = props.length > 0 || bind !== undefined || on !== undefined || pin !== undefined;
			if (changed || isMoved) out.push({ id: b.id, kind: changed ? 'changed' : 'moved', moved: isMoved, props, bind, on, pin, type: b.type });
		}
		for (const b of before.values()) if (!after.has(b.id)) out.push({ id: b.id, kind: 'removed', moved: false, props: [] });
		return out;
	}

	type Field = { key: 'title' | 'slug' | 'published'; label: string; before: string | null; after: string };
	const FIELDS = [
		['title', AGENT.fieldTitle],
		['slug', AGENT.fieldSlug],
		['published', AGENT.fieldPublished]
	] as const;
	const fieldText = (v: unknown) => (typeof v === 'boolean' ? (v ? AGENT.yes : AGENT.no) : show(v));

	/** Page-level fields the changeset changes; `before` is null on a new page. */
	function fields(c: ChangesetChange): Field[] {
		return FIELDS.filter(([key]) => !c.before || c.before[key] !== c.after[key]).map(([key, label]) => ({
			key,
			label,
			before: c.before ? fieldText(c.before[key]) : null,
			after: fieldText(c.after[key])
		}));
	}

	/** Whether the simulated `changes` show this op's effect. */
	function shown(op: ChangesetOp, n: number, changes: ChangesetChange[]): boolean {
		const has = (id: unknown) => changes.some((c) => c.page_id === id);
		switch (op.command) {
			case 'page.change':
			case 'page.set_block':
			case 'page.add_block':
				return has(op.input.page_id);
			case 'page.update':
				return has(op.input.id);
			case 'page.create':
				return has(`new-${n}`);
			case 'composition.save':
				return (changeset.pieces ?? []).some((p) => p.type === (op.input.piece as { type?: string } | undefined)?.type);
			default:
				return false;
		}
	}

	/** Backstop: ops approval would run that the card cannot show. */
	const unshown = $derived(
		current === 'proposed' ? (changeset.ops ?? []).filter((op, n) => !shown(op, n, changeset.changes)) : []
	);

	async function decide(kind: 'approve' | 'reject') {
		sending = kind;
		failure = '';
		try {
			await (kind === 'approve' ? approveChangeset : rejectChangeset)(changeset.id);
			status = kind === 'approve' ? 'approved' : 'rejected';
			ondecided?.(status);
		} catch (e) {
			if (e instanceof Problem) {
				if (e.code === 'changeset.stale') stale = true;
				failure = problemMessage(e);
			} else failure = NETWORK_ERROR;
		} finally {
			sending = null;
		}
	}

	const publicUrl = (slug: string) => (slug === 'home' ? '/' : `/${slug}`);
</script>

<article class="changeset" aria-label={changeset.summary}>
	<header>
		<p class="summary" dir="auto">{changeset.summary}</p>
		{#if current === 'proposed'}
			{#if isStale}<Badge tone="warning">{AGENT.stale}</Badge>{:else}<Badge tone="info">{AGENT.proposed}</Badge>{/if}
		{/if}
	</header>
	{#if changeset.from_file}<p role="note">{AGENT.fromFile}</p>{/if}
	{#if isStale}
		<p class="error" role="alert">{problemMessage(new Problem({ status: 409, title: '', detail: '', code: 'changeset.stale' }))}</p>
	{/if}
	{#each changeset.pieces ?? [] as p (p.type)}
		<p class="prop" data-testid="piece-{p.type}">
			<strong>{AGENT.newPiece}:</strong> <span dir="auto">{p.label}</span>{COMMA}{AGENT.version} {faDigits(p.version)}
		</p>
	{/each}
	{#each changeset.changes as c (c.page_id)}
		<section class="page-change">
			<h3><span dir="auto">{c.after.title}</span> <Ltr code text="/{c.slug}" /></h3>
			{#each fields(c) as f (f.key)}
				<div class="prop" data-testid="field-{f.key}"><strong>{f.label}</strong>
					{#if f.before !== null}<div class="before">{AGENT.before}: <span dir="auto">{f.before}</span></div>{/if}
					<div class="after">{AGENT.after}: <span dir="auto">{f.after}</span></div>
				</div>
			{/each}
			<ul class="blocks">
				{#each diff(c) as d (d.id)}
					<li>
						<Ltr code text={d.id} />
						{#if d.kind === 'added'}<Badge tone="success">{AGENT.added}</Badge>{/if}
						{#if d.kind === 'removed'}<Badge tone="danger">{AGENT.removed}</Badge>{/if}
						{#if d.moved}<Badge tone="info">{AGENT.moved}</Badge>{/if}
						{#each d.props as p (p.key)}
							<div class="prop"><Ltr code text={p.key} />
								{#if d.kind === 'changed'}<div class="before">{AGENT.before}: <span dir="auto">{p.before}</span></div>{/if}
								<div class="after">{AGENT.after}: <span dir="auto">{p.after}</span></div>
							</div>
						{/each}
						{#if d.bind}
							<div class="prop" data-testid="bind-{d.id}"><strong>{UI.bindData}</strong>
								{#if d.kind === 'changed'}<div class="before">{AGENT.before}: <Ltr code text={d.bind.before} /></div>{/if}
								<div class="after">{AGENT.after}: <Ltr code text={d.bind.after} /></div>
							</div>
						{/if}
						{#if d.pin}
							<div class="prop" data-testid="pin-{d.id}">
								<Ltr code text={d.type ?? ''} />: {AGENT.version} {faDigits(d.pin.before)} {AGENT.toVersion} {faDigits(d.pin.after)}
							</div>
						{/if}
						{#if d.on}
							<div class="prop" data-testid="on-{d.id}"><strong>{UI.actData}</strong>
								{#if d.kind === 'changed'}<div class="before">{AGENT.before}: <Ltr code text={d.on.before} /></div>{/if}
								<div class="after">{AGENT.after}: <Ltr code text={d.on.after} /></div>
							</div>
						{/if}
					</li>
				{/each}
			</ul>
			{#if current === 'proposed' && previewLink}
				<Link href={previewUrl(changeset.id, c.page_id)} external>{AGENT.preview}</Link>
			{/if}
		</section>
	{/each}
	{#if unshown.length}
		<section class="other-ops" data-testid="other-ops">
			<h3>{AGENT.otherOps}</h3>
			<ul>
				{#each unshown as op, i (i)}<li><Ltr code text={op.command} /></li>{/each}
			</ul>
		</section>
	{/if}
	{#if failure && !isStale}<p class="error" role="alert">{failure}</p>{/if}
	{#if current === 'approved' || current === 'applied'}
		<p class="ok">{AGENT.published}
			{#each changeset.changes as c (c.page_id)}
				<Link href={publicUrl(c.slug)} external>{AGENT.viewPage}</Link>
			{/each}
		</p>
	{:else if current === 'rejected'}
		<p class="muted">{AGENT.rejected}</p>
	{:else}
		<div class="actions" class:three={!!onpreview}>
			<Button variant="primary" loading={sending === 'approve'} disabled={sending !== null} onclick={() => decide('approve')}>{AGENT.approve}</Button>
			<Button variant="quiet" loading={sending === 'reject'} disabled={sending !== null} onclick={() => decide('reject')}>{AGENT.reject}</Button>
			{#if onpreview}<Button onclick={onpreview}>{PAGE_CONVERSATION.openProposal}</Button>{/if}
		</div>
	{/if}
</article>

<style>
	.changeset {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		margin-block-end: var(--space-gap-stack);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		overflow-wrap: anywhere;
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	.summary {
		margin: 0;
		font-weight: 700;
	}
	h3 {
		margin: 0 0 0.25rem;
		font-size: var(--font-size-md);
	}
	.blocks,
	.other-ops ul {
		margin: 0;
		padding-inline-start: 1.25rem;
	}
	.prop {
		margin-block: 0.25rem;
		font-size: var(--font-size-sm);
	}
	.before {
		color: var(--color-state-danger);
	}
	.after,
	.ok {
		color: var(--color-state-success);
	}
	.ok {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin: 0;
	}
	.muted {
		margin: 0;
		color: var(--color-text-muted);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	/* Approve, refuse and see it stay in one row on a narrow phone; the touch height is the kit's. */
	@media (max-width: 24rem) {
		.actions.three {
			gap: 0.25rem;
		}
		.actions.three :global(.btn) {
			padding-inline: 0.625rem;
		}
	}
</style>
