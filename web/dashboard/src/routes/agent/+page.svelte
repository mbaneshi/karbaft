<script lang="ts">
	import { onMount } from 'svelte';
	import { changesets, changeset as getChangeset, previewUrl } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { Button, ErrorPanel, Link, PageHeader, Sheet } from '$lib/components';
	import { Conversation } from '$lib/components/patterns';
	import { AGENT } from '$lib/messages/agent';
	import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetView } from '$lib/types';
	import ProposalPreview from '../e/[type]/[id]/ProposalPreview.svelte';

	/**
	 * The assistant on the kit: heading and explanation, and the conversation
	 * pattern (kept per browser session and restored from the API). A proposed
	 * change stands under the reply that made it, with the page as it would
	 * become beside the conversation (wide) or in a sheet (narrow). A pending
	 * changeset no reply here made is listed above the conversation. This screen can draw a view under
	 * a reply, so its turns ask for views.
	 */
	let cards = $state<ChangesetView[]>([]);
	let failure = $state('');
	let busy = $state(false);
	let count = $state(0);
	let chat = $state<ReturnType<typeof Conversation>>();

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	function addCard(c: ChangesetView) {
		if (!cards.some((x) => x.id === c.id)) cards = [...cards, c];
	}

	/** Changeset ids drawn under a reply; the rest of the cards stand above. */
	let placed = $state<string[]>([]);
	const above = $derived(cards.filter((c) => !placed.includes(c.id)));
	const card = (id: string) => cards.find((c) => c.id === id);

	// One decided since it was proposed is not in the pending list: read it, so
	// its place says what became of it.
	const asked = new Set<string>();
	$effect(() => {
		for (const id of placed) {
			if (card(id) || asked.has(id)) continue;
			asked.add(id);
			getChangeset(id).then(addCard, (e) => (failure = message(e)));
		}
	});

	function decided(id: string, status: string) {
		cards = cards.map((c) => (c.id === id ? { ...c, status: status as ChangesetView['status'] } : c));
		if (sheet === id) sheet = null;
	}

	const media = typeof matchMedia === 'function' ? matchMedia('(min-width: 64rem)') : null;
	let wide = $state(media?.matches ?? false);
	$effect(() => {
		const on = (e: MediaQueryListEvent) => (wide = e.matches);
		media?.addEventListener('change', on);
		return () => media?.removeEventListener('change', on);
	});

	const pageOf = (c: ChangesetView | undefined) => (c?.status === 'proposed' ? c.changes[0]?.page_id : undefined);
	/** Wide: the newest proposal of this conversation that changes a page and is still open. */
	const beside = $derived(wide ? placed.map(card).findLast((c) => pageOf(c)) : undefined);
	/** Narrow: the proposal whose preview is open in the sheet. */
	let sheet = $state<string | null>(null);
	const inSheet = $derived(sheet ? card(sheet) : undefined);
	// One wish, one control: where the screen draws the preview, the card does
	// not offer it again. A proposal of several pages keeps the card's links,
	// since the drawn preview shows one.
	const shown = (c: ChangesetView) => !!pageOf(c) && c.changes.length === 1 && (!wide || beside?.id === c.id);

	onMount(async () => {
		try {
			for (const c of await changesets('proposed')) addCard(c);
		} catch (e) {
			failure = message(e);
		}
	});
</script>

<PageHeader title={AGENT.nav} description={AGENT.intro}>
	{#snippet actions()}
		{#if count}<Button icon="plus" onclick={() => chat?.startOver()} disabled={busy}>{AGENT.newConversation}</Button>{/if}
	{/snippet}
</PageHeader>

<div class="layout" class:split={!!beside}>
	<div class="agent">
		{#if above.length}
			<section class="pending" aria-labelledby="agent-pending">
				<h2 id="agent-pending">{AGENT.pending}</h2>
				<p class="hint">{AGENT.pendingIntro}</p>
				{#each above as c (c.id)}
					<ChangesetCard changeset={c} ondecided={(s) => decided(c.id, s)} />
				{/each}
			</section>
		{/if}
		{#if failure}<ErrorPanel message={failure} />{/if}

		<Conversation
			bind:this={chat}
			bind:busy
			bind:count
			bind:placed
			views
			storageKey="agent.conversation"
			onproposal={async (id) => addCard(await getChangeset(id))}
		>
			{#snippet under(id)}
				{@const c = card(id)}
				{#if c}
					<ChangesetCard changeset={c} previewLink={!shown(c)} ondecided={(s) => decided(id, s)} />
					{#if !wide && pageOf(c)}
						<Button onclick={() => (sheet = id)}>{PAGE_CONVERSATION.openProposal}</Button>
					{/if}
				{/if}
			{/snippet}
		</Conversation>
	</div>
	{#if beside}
		<aside class="beside">
			<ProposalPreview changeset={beside} pageId={pageOf(beside)!} ondecided={(s) => decided(beside.id, s)} />
		</aside>
	{/if}
</div>

{#if !wide && inSheet && pageOf(inSheet)}
	<Sheet bind:open={() => true, (v) => !v && (sheet = null)} title={PAGE_CONVERSATION.proposal}>
		<ProposalPreview changeset={inSheet} pageId={pageOf(inSheet)!} ondecided={(s) => decided(inSheet.id, s)} />
		<p class="tab"><Link href={previewUrl(inSheet.id, pageOf(inSheet)!)} external>{AGENT.previewTab}</Link></p>
	</Sheet>
{/if}

<style>
	.agent {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-section);
		max-inline-size: 48rem;
		min-inline-size: 0;
	}
	.tab {
		margin: var(--space-gap-stack) 0 0;
		font-size: var(--font-size-sm);
	}
	.layout.split {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: var(--space-gap-section);
		align-items: start;
	}
	:global(main:has(.layout.split)) {
		max-inline-size: none;
	}
	.beside {
		position: sticky;
		inset-block-start: var(--space-gap-section);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.hint {
		margin: 0.25rem 0 var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
