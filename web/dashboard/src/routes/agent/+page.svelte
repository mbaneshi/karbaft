<script lang="ts">
	import { onMount } from 'svelte';
	import { chat, changesets, conversation, changeset as getChangeset } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { AGENT } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetView, ChatMessage } from '$lib/types';

	const KEY = 'agent.conversation';

	let messages = $state<ChatMessage[]>([]);
	let cards = $state<ChangesetView[]>([]);
	let text = $state('');
	let busy = $state(false);
	let failure = $state('');
	let conversationId = $state<string | null>(null);

	const visible = $derived(messages.filter((m) => m.content !== ''));

	function addCard(c: ChangesetView) {
		if (!cards.some((x) => x.id === c.id)) cards = [...cards, c];
	}

	onMount(async () => {
		try {
			for (const c of await changesets('proposed')) addCard(c);
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
		const id = sessionStorage.getItem(KEY);
		if (!id) return;
		try {
			messages = (await conversation(id)).messages;
			conversationId = id;
		} catch (e) {
			if (e instanceof Problem && e.code === 'agent.conversation_not_found') {
				sessionStorage.removeItem(KEY);
			} else failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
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
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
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
</script>

<section class="agent">
	<ol class="messages">
		{#each visible as m, i (i)}
			<li class={m.role === 'user' ? 'user' : 'assistant'}><div class="bubble" dir="auto">{m.content}</div></li>
		{/each}
	</ol>
	{#if busy}<p class="thinking">{AGENT.thinking}</p>{/if}
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	{#each cards as c (c.id)}
		<ChangesetCard changeset={c} />
	{/each}
	<form onsubmit={(e) => { e.preventDefault(); void send(); }}>
		<textarea bind:value={text} {onkeydown} disabled={busy} rows="3" dir="auto" placeholder={AGENT.placeholder} aria-label={AGENT.placeholder}></textarea>
		<button type="submit" disabled={busy}>{AGENT.send}</button>
	</form>
</section>

<style>
	.messages { list-style: none; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; }
	.user { align-self: flex-start; }
	.assistant { align-self: flex-end; }
	.bubble { padding: 0.5rem 0.75rem; border-radius: var(--radius-card); background: var(--color-surface-raised); border: 1px solid var(--line); white-space: pre-wrap; }
	.user .bubble { background: var(--color-surface-inverse); color: var(--color-text-on-inverse); border-color: var(--color-surface-inverse); }
	.error { color: var(--bad); }
	form { display: flex; flex-direction: column; gap: 0.5rem; }
	textarea { font: inherit; }
</style>
