<script lang="ts">
	import { onMount } from 'svelte';
	import { changesets, changeset as getChangeset } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { Button, ErrorPanel, PageHeader } from '$lib/components';
	import { Conversation } from '$lib/components/patterns';
	import { AGENT } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetView } from '$lib/types';

	/**
	 * The assistant on the kit: heading and explanation, pending changesets
	 * to approve or reject, and the conversation pattern (kept per browser
	 * session and restored from the API). This screen can draw a view under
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

<div class="agent">
	{#if cards.length}
		<section class="pending" aria-labelledby="agent-pending">
			<h2 id="agent-pending">{AGENT.pending}</h2>
			<p class="hint">{AGENT.pendingIntro}</p>
			{#each cards as c (c.id)}
				<ChangesetCard changeset={c} />
			{/each}
		</section>
	{/if}
	{#if failure}<ErrorPanel message={failure} />{/if}

	<Conversation
		bind:this={chat}
		bind:busy
		bind:count
		views
		storageKey="agent.conversation"
		onproposal={async (id) => addCard(await getChangeset(id))}
	/>
</div>

<style>
	.agent {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-section);
		max-inline-size: 48rem;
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
