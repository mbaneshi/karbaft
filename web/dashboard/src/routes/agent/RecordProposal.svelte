<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import type { InboxItem } from '$lib/api/inbox';
	import { Button, Link } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { AGENT } from '$lib/messages/agent';
	import { canApprove, decide, isRefusal, previewOf } from '../inbox/logic';
	import { INBOX } from '../inbox/messages';
	import Preview from '../inbox/Preview.svelte';

	/**
	 * One proposed record (a new product, a changed question) under the reply
	 * that filed it: what approving would change, then approve or refuse. It is
	 * the inbox's own item and its own call, so the server decides as it does
	 * there; there is no «approve all». After a decision the card stays and
	 * says what happened; what was proposed stays readable.
	 */
	let {
		item,
		kind,
		labels = {},
		titleField = ''
	}: {
		item: InboxItem;
		/** The record type's own label («محصول»). */
		kind?: string;
		labels?: Record<string, string>;
		titleField?: string;
	} = $props();

	let outcome = $state<'approved' | 'rejected' | null>(null);
	let made = $state<string | null>(null);
	let failure = $state('');
	let busy = $state(false);

	const preview = $derived(previewOf(item));
	const title = $derived.by(() => {
		const t = preview.kind === 'changes' ? preview.record[titleField] : undefined;
		return typeof t === 'string' ? t : '';
	});
	/** Where the record can be seen once approved: none for a deleted one. */
	const href = $derived(
		preview.kind === 'changes' && preview.verb !== 'delete' && made ? `${base}/e/${preview.type}/${made}` : null
	);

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
	<p class="summary" dir="auto">{item.summary}</p>
	{#if preview.kind === 'changes'}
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
	{:else if canApprove(item)}
		<div class="actions">
			<Button variant="primary" disabled={busy} onclick={() => run(true)}>{INBOX.approve}</Button>
			<Button variant="quiet" disabled={busy} onclick={() => run(false)}>{INBOX.reject}</Button>
		</div>
	{:else}
		<p class="note">{AGENT.whoApproves}</p>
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
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
