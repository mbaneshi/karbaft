<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { chat, changesets, conversation, changeset as getChangeset } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { Button, EmptyState, ErrorPanel, Field, PageHeader } from '$lib/components';
	import { AGENT, AGENT_EXAMPLES, useExampleLabel } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetView, ChatMessage } from '$lib/types';

	/**
	 * The assistant on the kit: heading and explanation, the conversation
	 * (kept per browser session and restored from the API), example requests
	 * while it is empty, pending changesets to approve or reject, and the
	 * message box with its send button.
	 */
	const KEY = 'agent.conversation';

	let messages = $state<ChatMessage[]>([]);
	let cards = $state<ChangesetView[]>([]);
	let text = $state('');
	let busy = $state(false);
	let failure = $state('');
	let conversationId = $state<string | null>(null);

	const visible = $derived(messages.filter((m) => m.content !== ''));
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
		const id = sessionStorage.getItem(KEY);
		if (!id) return;
		try {
			messages = (await conversation(id)).messages;
			conversationId = id;
		} catch (e) {
			if (e instanceof Problem && e.code === 'agent.conversation_not_found') sessionStorage.removeItem(KEY);
			else failure = message(e);
		}
	});

	async function send() {
		const t = text.trim();
		if (!t || busy) return;
		busy = true;
		failure = '';
		messages = [...messages, { role: 'user', content: t }];
		text = '';
		try {
			const r = await chat(t, conversationId);
			conversationId = r.conversation_id;
			sessionStorage.setItem(KEY, r.conversation_id);
			messages = [...messages, { role: 'assistant', content: r.reply }];
			if (r.changeset_id) addCard(await getChangeset(r.changeset_id));
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
			e.preventDefault();
			void send();
		}
	}

	async function useExample(t: string) {
		text = t;
		await tick();
		document.getElementById('agent-message')?.focus();
	}

	function startOver() {
		sessionStorage.removeItem(KEY);
		conversationId = null;
		messages = [];
		failure = '';
	}
</script>

<PageHeader title={AGENT.nav} description={AGENT.intro}>
	{#snippet actions()}
		{#if visible.length}<Button icon="plus" onclick={startOver} disabled={busy}>{AGENT.newConversation}</Button>{/if}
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

	<section class="conversation" aria-labelledby="agent-conversation">
		<h2 id="agent-conversation" class="kit-visually-hidden">{AGENT.conversation}</h2>
		{#if visible.length === 0 && !busy}
			<EmptyState title={AGENT.emptyTitle} text={AGENT.emptyText} icon="assistant">
				{#snippet action()}
					<ul class="examples">
						{#each AGENT_EXAMPLES as ex (ex)}
							<li><Button variant="secondary" aria-label={useExampleLabel(ex)} onclick={() => useExample(ex)}>{ex}</Button></li>
						{/each}
					</ul>
				{/snippet}
			</EmptyState>
		{:else}
			<ol class="messages">
				{#each visible as m, i (i)}
					<li class={m.role === 'user' ? 'user' : 'assistant'}>
						<span class="who">{m.role === 'user' ? AGENT.you : AGENT.assistant}</span>
						<div class="bubble" dir="auto">{m.content}</div>
					</li>
				{/each}
			</ol>
		{/if}
		{#if busy}<p class="thinking" role="status">{AGENT.thinking}</p>{/if}
		{#if failure}<ErrorPanel message={failure} />{/if}
	</section>

	<form
		class="composer"
		onsubmit={(e) => {
			e.preventDefault();
			void send();
		}}
	>
		<Field id="agent-message" label={AGENT.message} hint={AGENT.messageHint}>
			{#snippet control({ id, describedby })}
				<!-- RTL while empty, so the caret and any punctuation start on the right; then the text decides. -->
				<textarea
					{id}
					class="kit-input"
					rows="3"
					dir={text.trim() ? 'auto' : 'rtl'}
					aria-describedby={describedby}
					bind:value={text}
					{onkeydown}
					disabled={busy}
				></textarea>
			{/snippet}
		</Field>
		<div class="send">
			<Button type="submit" variant="primary" icon="arrow-forward" loading={busy}>{AGENT.send}</Button>
		</div>
	</form>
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
	.examples {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		align-items: stretch;
	}
	.examples :global(.btn) {
		inline-size: 100%;
		white-space: normal;
		text-align: start;
		padding-block: 0.5rem;
	}
	.messages {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.messages li {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		max-inline-size: min(36rem, 90%);
	}
	.user {
		align-self: flex-start;
	}
	.assistant {
		align-self: flex-end;
	}
	.who {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.bubble {
		padding: 0.5rem 0.75rem;
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.user .bubble {
		background: var(--color-surface-selected);
		border-color: var(--color-border-strong);
	}
	.thinking {
		margin: var(--space-gap-stack) 0 0;
		color: var(--color-text-muted);
	}
	.composer {
		display: flex;
		flex-direction: column;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	textarea.kit-input {
		padding-block: 0.5rem;
		resize: vertical;
	}
	.send {
		display: flex;
		justify-content: flex-end;
	}
</style>
