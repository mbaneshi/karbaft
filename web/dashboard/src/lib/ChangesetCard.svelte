<script lang="ts">
	import { approveChangeset, previewUrl, rejectChangeset } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { AGENT } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetChange, ChangesetOp, ChangesetView, PageBlock } from './types';

	let { changeset, ondecided }: { changeset: ChangesetView; ondecided?: (status: string) => void } =
		$props();

	let status = $state('');
	let failure = $state('');
	let busy = $state(false);
	let stale = $state(false);

	const current = $derived(status || changeset.status);
	const isStale = $derived(stale || (changeset.stale && current === 'proposed'));

	type Diff = { id: string; kind: 'added' | 'changed'; props: { key: string; before: string; after: string }[] };

	const show = (v: unknown) => (typeof v === 'string' ? v : JSON.stringify(v ?? ''));

	function blocks(p: ChangesetChange['before']): Map<string, PageBlock> {
		const m = new Map<string, PageBlock>();
		for (const s of p?.doc.sections ?? []) for (const b of s.blocks) m.set(b.id, b);
		return m;
	}

	function diff(c: ChangesetChange): Diff[] {
		const before = blocks(c.before);
		const out: Diff[] = [];
		for (const b of blocks(c.after).values()) {
			const old = before.get(b.id);
			if (!old) {
				out.push({
					id: b.id,
					kind: 'added',
					props: Object.entries(b.props).map(([key, v]) => ({ key, before: '', after: show(v) }))
				});
				continue;
			}
			const keys = new Set([...Object.keys(old.props), ...Object.keys(b.props)]);
			const props = [...keys]
				.filter((k) => JSON.stringify(old.props[k]) !== JSON.stringify(b.props[k]))
				.map((key) => ({ key, before: show(old.props[key]), after: show(b.props[key]) }));
			if (props.length) out.push({ id: b.id, kind: 'changed', props });
		}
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
			case 'page.set_block':
			case 'page.add_block':
				return has(op.input.page_id);
			case 'page.update':
				return has(op.input.id);
			case 'page.create':
				return has(`new-${n}`);
			default:
				return false;
		}
	}

	/** Backstop: ops approval would run that the card cannot show. */
	const unshown = $derived(
		current === 'proposed' ? (changeset.ops ?? []).filter((op, n) => !shown(op, n, changeset.changes)) : []
	);

	async function decide(kind: 'approve' | 'reject') {
		busy = true;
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
			busy = false;
		}
	}

	const publicUrl = (slug: string) => (slug === 'home' ? '/' : `/${slug}`);
</script>

<article class="changeset">
	<p class="summary" dir="auto">{changeset.summary}</p>
	{#if isStale}
		<p class="error" role="alert">{problemMessage(new Problem({ status: 409, title: '', detail: '', code: 'changeset.stale' }))}</p>
	{/if}
	{#each changeset.changes as c (c.page_id)}
		<section class="page-change">
			<h3 dir="auto">{c.after.title} <small dir="ltr">/{c.slug}</small></h3>
			{#each fields(c) as f (f.key)}
				<div class="prop" data-testid="field-{f.key}"><strong>{f.label}</strong>
					{#if f.before !== null}<div class="before">{AGENT.before}: <span dir="auto">{f.before}</span></div>{/if}
					<div class="after">{AGENT.after}: <span dir="auto">{f.after}</span></div>
				</div>
			{/each}
			<ul>
				{#each diff(c) as d (d.id)}
					<li>
						<strong dir="ltr">{d.id}</strong>
						{#if d.kind === 'added'}<em>{AGENT.added}</em>{/if}
						{#each d.props as p (p.key)}
							<div class="prop"><code dir="ltr">{p.key}</code>
								{#if d.kind === 'changed'}<div class="before">{AGENT.before}: <span dir="auto">{p.before}</span></div>{/if}
								<div class="after">{AGENT.after}: <span dir="auto">{p.after}</span></div>
							</div>
						{/each}
					</li>
				{/each}
			</ul>
			{#if current === 'proposed'}
				<a href={previewUrl(changeset.id, c.page_id)} target="_blank" rel="noopener">{AGENT.preview}</a>
			{/if}
		</section>
	{/each}
	{#if unshown.length}
		<section class="other-ops" data-testid="other-ops">
			<h3>{AGENT.otherOps}</h3>
			<ul>
				{#each unshown as op, i (i)}<li><code dir="ltr">{op.command}</code></li>{/each}
			</ul>
		</section>
	{/if}
	{#if failure && !isStale}<p class="error" role="alert">{failure}</p>{/if}
	{#if current === 'approved' || current === 'applied'}
		<p class="ok">{AGENT.published}
			{#each changeset.changes as c (c.page_id)}
				<a href={publicUrl(c.slug)} target="_blank" rel="noopener">{AGENT.viewPage}</a>
			{/each}
		</p>
	{:else if current === 'rejected'}
		<p>{AGENT.rejected}</p>
	{:else}
		<div class="actions">
			<button type="button" disabled={busy} onclick={() => decide('approve')}>{AGENT.approve}</button>
			<button type="button" disabled={busy} onclick={() => decide('reject')}>{AGENT.reject}</button>
		</div>
	{/if}
</article>

<style>
	.changeset { border: 1px solid var(--line); border-radius: var(--radius-card); padding: 0.75rem; background: var(--color-surface-raised); margin-block: 0.5rem; }
	.before { color: var(--bad); }
	.after, .ok { color: var(--good); }
	.error { color: var(--bad); }
	.actions { display: flex; gap: 0.5rem; }
</style>
