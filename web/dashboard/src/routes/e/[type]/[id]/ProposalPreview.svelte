<script lang="ts">
	import { base } from '$app/paths';
	import { refusedVeil } from '$lib/pageOps';
	import { approveChangeset, changesetPreview, rejectChangeset } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, Link } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { AGENT } from '$lib/messages/agent';
	import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
	import type { ChangesetView } from '$lib/types';
	import PreviewFrame from '../../../settings/PreviewFrame.svelte';

	/**
	 * The assistant's proposal for this page, drawn by the public renderer
	 * exactly as approval would leave it (`GET /v1/changesets/{id}/preview/{page}`),
	 * with the existing approve and reject actions of the changeset beside it.
	 * A proposal that changes only another page says so and links to the
	 * assistant screen instead.
	 */
	let {
		changeset,
		pageId,
		ondecided
	}: {
		changeset: ChangesetView;
		pageId: string;
		ondecided: (status: 'approved' | 'rejected') => void;
	} = $props();

	let html = $state('');
	let elsewhere = $state(false);
	let failure = $state('');
	let busy = $state(false);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	$effect(() => {
		const id = changeset.id;
		const ctl = new AbortController();
		html = '';
		elsewhere = false;
		failure = '';
		changesetPreview(id, pageId, ctl.signal).then(
			(h) => (html = h),
			(e) => {
				if (ctl.signal.aborted) return;
				if (e instanceof Problem && e.code === 'changeset.not_found') elsewhere = true;
				else failure = message(e);
			}
		);
		return () => ctl.abort();
	});

	async function decide(kind: 'approve' | 'reject') {
		busy = true;
		failure = '';
		try {
			await (kind === 'approve' ? approveChangeset : rejectChangeset)(changeset.id);
			ondecided(kind === 'approve' ? 'approved' : 'rejected');
		} catch (e) {
			failure = (e instanceof Problem && refusedVeil(e, changeset.ops, changeset.changes)) || message(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="proposal" aria-labelledby="proposal-title" aria-busy={!html && !elsewhere && !failure}>
	<h2 id="proposal-title">{PAGE_CONVERSATION.proposal}</h2>
	<p class="summary" dir="auto">{changeset.summary}</p>
	{#if elsewhere}
		<p class="note">{PAGE_CONVERSATION.otherPage} <Link href="{base}/agent">{AGENT.nav}</Link></p>
	{:else if html}
		<p class="note">{PAGE_CONVERSATION.proposalHint}</p>
		<PreviewFrame idPrefix="proposal-preview" {html} height="36rem" />
	{:else if !failure}
		<p class="note" role="status">{PAGE_CONVERSATION.loading}</p>
	{/if}
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	<div class="actions">
		<Button variant="primary" disabled={busy || elsewhere} onclick={() => decide('approve')}>{PAGE_CONVERSATION.approve}</Button>
		<Button variant="quiet" disabled={busy} onclick={() => decide('reject')}>{PAGE_CONVERSATION.reject}</Button>
	</div>
</section>

<style>
	.proposal {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-text-brand);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.summary {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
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
</style>
