<script lang="ts">
	import { tick } from 'svelte';
	import { jalali } from './jalali';
	import { whoActed } from './actors';
	import { Button, Dialog, Ltr, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { Problem, NETWORK_ERROR } from '$lib/api';
	import { documentGet, documentHistory, documentPin, documentRevert, documentUnpin, type DocVersionMeta } from '$lib/api/documents';
	import { problemMessage } from '$lib/messages';
	import { DOC_HISTORY } from '$lib/messages/docHistory';
	import Revisions from './Revisions.svelte';
	import type { Revision } from './types';
	import { phrase } from '$lib/phrase';

	/**
	 * The saved versions of one document (a page, or the site theme), newest first:
	 * view one read-only, revert to it, keep it past the daily cleanup. `head` is the
	 * version the editor holds; a revert is checked against it. `older` adds the
	 * pre-versioning event-log list behind a link.
	 */
	let {
		kind,
		id,
		head,
		onreverted,
		dirty = false,
		older
	}: {
		kind: string;
		id: string;
		head: number;
		onreverted: (version: number) => void;
		/** The form holds edits that are not saved; a revert would drop them. */
		dirty?: boolean;
		older?: { revisions: Revision[]; onrestore: (data: Record<string, unknown>) => void };
	} = $props();

	const PAGE = 20;
	const MAX = 100;
	let items = $state<DocVersionMeta[]>([]);
	let more = $state(false);
	let failure = $state('');
	let stale = $state(false);
	let busy = $state(false);
	let viewing = $state<{ version: number; text: string } | null>(null);
	let target = $state<number | null>(null);
	let confirming = $state(false);
	let showOlder = $state(false);
	let region = $state<HTMLElement | null>(null);
	let problem = $state('');
	const staleText = $derived(kind === 'settings:theme' ? DOC_HISTORY.staleTheme : DOC_HISTORY.stale);

	const fail = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	let latest = 0;
	/** Loads a page of versions; an answer older than the latest request is ignored. */
	async function load(before?: number, limit = PAGE) {
		const mine = ++latest;
		try {
			const r = await documentHistory(kind, id, before === undefined ? { limit } : { before, limit });
			if (mine !== latest) return;
			items = before === undefined ? r.items : [...items, ...r.items];
			more = r.items.length === limit;
			failure = '';
		} catch (e) {
			if (mine !== latest) return;
			failure = fail(e) || DOC_HISTORY.loadFailed;
		}
	}

	/** Reloads what is on screen: as many versions as are loaded, not just the first page. */
	const reload = () => load(undefined, Math.min(MAX, Math.max(PAGE, items.length)));

	$effect(() => {
		void kind;
		void id;
		void head;
		stale = false;
		problem = '';
		viewing = null;
		void load();
	});

	async function view(v: number) {
		try {
			const r = await documentGet(kind, id, v);
			viewing = { version: v, text: JSON.stringify(r.body, null, 2) };
			await tick();
			region?.querySelector('button')?.focus();
		} catch (e) {
			toasts.show(fail(e), 'danger', 0);
		}
	}

	function ask(v: number) {
		target = v;
		confirming = true;
	}

	async function revert() {
		if (target === null) return;
		busy = true;
		try {
			const r = await documentRevert(kind, id, target, head);
			confirming = false;
			stale = false;
			problem = '';
			toasts.show(DOC_HISTORY.reverted, 'success');
			onreverted(r.version);
			await reload();
		} catch (e) {
			confirming = false;
			if (e instanceof Problem && e.code === 'entity.conflict') stale = true;
			else problem = fail(e);
		} finally {
			busy = false;
		}
	}

	async function toggleKeep(m: DocVersionMeta) {
		try {
			if (m.pinned) await documentUnpin(kind, id, m.version);
			else await documentPin(kind, id, m.version);
			toasts.show(m.pinned ? DOC_HISTORY.unkept_toast : DOC_HISTORY.kept_toast, 'success');
			await reload();
		} catch (e) {
			toasts.show(fail(e), 'danger', 0);
		}
	}
</script>

<section class="doc-history" aria-labelledby="doc-history-title">
	<h2 id="doc-history-title">{DOC_HISTORY.title}</h2>
	<p class="intro">{DOC_HISTORY.intro}</p>
	{#if stale}<p class="alert" role="alert">{staleText}</p>{/if}
	{#if problem}<p class="alert" role="alert">{problem}</p>{/if}
	{#if failure}
		<p class="alert" role="alert">{failure}</p>
	{:else if items.length === 0}
		<p class="muted">{DOC_HISTORY.empty}</p>
	{:else}
		<ol>
			{#each items as m (m.version)}
				{@const by = whoActed({ actor: m.author, actor_kind: m.author_kind, actor_name: m.author_name })}
				<li>
					<div class="what" id="doc-v-{m.version}">
						<span class="version">{phrase(DOC_HISTORY.version, { n: faDigits(String(m.version)) })}</span>
						{#if m.version === head}<span class="muted">{DOC_HISTORY.current}</span>{/if}
						{#if m.pinned}<span class="kept">{DOC_HISTORY.kept}{m.pinned.label ? ` · ${m.pinned.label}` : ''}</span>{/if}
						<span class="muted"
							><time datetime={m.at}>{jalali(m.at)}</time> ·
							{#if by.label}{by.label}{/if}{#if by.name}<Ltr text={by.name} />{/if}</span
						>
					</div>
					<div class="actions">
						<Button variant="quiet" aria-describedby="doc-v-{m.version}" onclick={() => view(m.version)}>{DOC_HISTORY.view}</Button>
						{#if m.version !== head}
							<Button variant="quiet" aria-describedby="doc-v-{m.version}" onclick={() => ask(m.version)}>{DOC_HISTORY.revert}</Button>
						{/if}
						<Button variant="quiet" aria-describedby="doc-v-{m.version}" onclick={() => toggleKeep(m)}
							>{m.pinned ? DOC_HISTORY.unkeep : DOC_HISTORY.keep}</Button
						>
					</div>
				</li>
			{/each}
		</ol>
		{#if more}<Button variant="quiet" onclick={() => load(items[items.length - 1].version)}>{DOC_HISTORY.more}</Button>{/if}
	{/if}
	{#if viewing}
		<div class="viewing" role="region" aria-label={DOC_HISTORY.viewRegion} bind:this={region}>
			<p class="muted">{phrase(DOC_HISTORY.viewing, { n: faDigits(String(viewing.version)) })}</p>
			<pre dir="ltr">{viewing.text}</pre>
			<Button variant="quiet" onclick={() => (viewing = null)}>{DOC_HISTORY.close}</Button>
		</div>
	{/if}
	{#if older}
		<p>
			<Button variant="quiet" onclick={() => (showOlder = !showOlder)}>{showOlder ? DOC_HISTORY.olderHide : DOC_HISTORY.older}</Button>
		</p>
		{#if showOlder}<Revisions revisions={older.revisions} onrestore={older.onrestore} idPrefix="old-rev-" />{/if}
	{/if}
</section>

<Dialog bind:open={confirming} title={DOC_HISTORY.revertTitle} description={DOC_HISTORY.revertText}>
	{#if dirty}<p class="alert">{DOC_HISTORY.unsaved}</p>{/if}
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (confirming = false)}>{DOC_HISTORY.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={revert}>{DOC_HISTORY.revertConfirm}</Button>
	{/snippet}
</Dialog>

<style>
	.doc-history {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.intro {
		margin: 0.25rem 0 var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	li:first-child {
		border-block-start: 0;
	}
	.what,
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem var(--space-gap-inline);
		align-items: baseline;
	}
	.version {
		font-weight: 700;
	}
	.kept {
		font-size: var(--font-size-sm);
		color: var(--color-state-success, inherit);
	}
	.muted {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.alert {
		color: var(--color-state-danger);
	}
	.viewing pre {
		max-block-size: 20rem;
		overflow: auto;
		padding: 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		white-space: pre-wrap;
	}
</style>
