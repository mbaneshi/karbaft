<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { chat, conversation } from '$lib/api/agent';
	import { siteInfo } from '$lib/api/site';
	import { uploadFile } from '$lib/api/storage';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import Button from '../Button.svelte';
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Field from '../Field.svelte';
	import { AGENT, AGENT_EXAMPLES, attachLimit, attachedName, documentNote, documentTooLarge, readPages, readStart, useExampleLabel, viewNth } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChatContext, ChatMessage, ChatReply } from '$lib/types';
	import AnswerView from '$lib/view/AnswerView.svelte';

	/**
	 * The conversation with the assistant (catalog pattern `conversation`):
	 * the messages, example requests while it is empty, a "thinking" line, the
	 * error panel and the message box. One turn is `POST /v1/agent/chat`; a
	 * turn that proposes a change hands its changeset id to `onproposal`, and
	 * the screen decides where the proposal is shown. Used by the assistant
	 * screen and by the page editor (with the page as `context`). With `views`
	 * a turn says it can draw a view, and a reply that carries one gets it
	 * under its text (catalog pattern `answer-view`). Where the server says so
	 * (`documents` of site info), one document can go with a message.
	 */
	let {
		idPrefix = 'agent',
		label = AGENT.conversation,
		storageKey = null,
		context = null,
		examples = AGENT_EXAMPLES,
		initial = [],
		error = '',
		variant = 'screen',
		views = false,
		busy = $bindable(false),
		count = $bindable(0),
		onproposal
	}: {
		/** Prefix of the element ids (two conversations never share one). */
		idPrefix?: string;
		/** The accessible name of the conversation region (unique when a screen has several). */
		label?: string;
		/** sessionStorage key for the conversation id; null keeps nothing (the gallery). */
		storageKey?: string | null;
		/** What the turns are about, checked by the server. */
		context?: ChatContext | null;
		examples?: readonly string[];
		/** Messages to start from (fixtures); a stored conversation replaces them. */
		initial?: ChatMessage[];
		/** An error to start with (fixtures). */
		error?: string;
		/** `screen`: grows with the page. `panel`: the messages scroll inside a fixed height. */
		variant?: 'screen' | 'panel';
		/** This screen draws a reply's view: each turn asks for views, and a view is drawn under its reply. */
		views?: boolean;
		/** True while a turn runs. */
		busy?: boolean;
		/** Visible messages, for the screen's own controls. */
		count?: number;
		onproposal?: (changesetId: string) => void | Promise<void>;
	} = $props();

	// The props seed the state once; the conversation owns it afterwards.
	// svelte-ignore state_referenced_locally
	let messages = $state<Shown[]>([...initial]);
	let text = $state('');
	// svelte-ignore state_referenced_locally
	let failure = $state(error);
	let conversationId = $state<string | null>(null);
	/** The server takes a document from this person on this site. */
	let documents = $state(false);
	/** The largest file the server reads now. */
	let largest = $state<number>();
	/** Under a tenth of a megabyte is no file at all. */
	const noRoom = $derived(largest !== undefined && largest < 104858);
	let attached = $state<{ id: string; name: string } | null>(null);
	let attaching = $state(false);
	let picker = $state<HTMLInputElement>();

	/** A message, with what this screen alone knows about its document. */
	type Shown = ChatMessage & { file?: string; note?: string };

	/** The line under an answer about what was read of its document. */
	function partRead(read: ChatReply['document']) {
		if (!read) return undefined;
		const { pages_read: n, pages_total: total, chars } = read;
		const cut = !read.truncated ? [] : [n !== null && total !== null && n < total ? readPages(n, total) : readStart(chars)];
		return [...cut, ...(read.notes ?? []).map((note) => documentNote(note.kind, note.count))].join(' ') || undefined;
	}

	const visible = $derived(messages.filter((m) => m.content !== '' || (views && !!m.view)));
	/** The newest answer with a view draws by itself; an older one reads when the person asks. */
	const newest = $derived(views ? visible.findLastIndex((m) => !!m.view) : -1);
	/** A name of its own for each view's region, in the order of the answers. */
	const viewNames = $derived.by(() => {
		let n = 0;
		return visible.map((m) => (m.view ? (++n === 1 ? AGENT.viewLabel : viewNth(n)) : ''));
	});
	$effect(() => {
		count = visible.length;
	});
	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const boxId = $derived(`${idPrefix}-message`);

	async function offerDocuments() {
		try {
			const info = await siteInfo();
			documents = info.documents === true;
			largest = info.document_max_bytes;
		} catch {
			documents = false;
		}
	}

	async function attach(input: HTMLInputElement) {
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		attaching = true;
		failure = '';
		try {
			// The limit follows the free memory, so it is asked again.
			await offerDocuments();
			if (noRoom || (largest !== undefined && file.size > largest)) {
				failure = noRoom ? AGENT.attachNoRoom : documentTooLarge(largest!);
				return;
			}
			const stored = await uploadFile(file);
			attached = { id: stored.id, name: file.name };
		} catch (e) {
			failure = message(e);
		} finally {
			attaching = false;
		}
	}

	onMount(async () => {
		void offerDocuments();
		const id = storageKey ? sessionStorage.getItem(storageKey) : null;
		if (!id) return;
		try {
			messages = (await conversation(id)).messages;
			conversationId = id;
		} catch (e) {
			if (e instanceof Problem && e.code === 'agent.conversation_not_found') sessionStorage.removeItem(storageKey!);
			else failure = message(e);
		}
	});

	async function send() {
		const t = text.trim();
		if (!t || busy || attaching) return;
		busy = true;
		failure = '';
		const sent = attached;
		messages = [...messages, { role: 'user', content: t, ...(sent ? { file: sent.name } : {}) }];
		text = '';
		attached = null;
		try {
			const options = { ...(views ? { views: true } : {}), ...(sent ? { document: sent.id } : {}) };
			const r = views || sent ? await chat(t, conversationId, context, options) : await chat(t, conversationId, context);
			conversationId = r.conversation_id;
			if (storageKey) sessionStorage.setItem(storageKey, r.conversation_id);
			const note = partRead(r.document);
			messages = [...messages, { role: 'assistant', content: r.reply, ...(r.view ? { view: r.view } : {}), ...(note ? { note } : {}) }];
			if (r.changeset_id) await onproposal?.(r.changeset_id);
		} catch (e) {
			failure = message(e);
			// A refused turn keeps its document, so it need not be chosen again.
			attached = sent;
		} finally {
			busy = false;
			if (sent) void offerDocuments();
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
		document.getElementById(boxId)?.focus();
	}

	/** Forgets the conversation (and its stored id) and shows the examples again. */
	export function startOver() {
		if (storageKey) sessionStorage.removeItem(storageKey);
		conversationId = null;
		messages = [];
		attached = null;
		failure = '';
	}
</script>

<section class="conversation" class:panel={variant === 'panel'} aria-labelledby="{idPrefix}-conversation">
	<h2 id="{idPrefix}-conversation" class="kit-visually-hidden">{label}</h2>
	{#if visible.length === 0 && !busy}
		<EmptyState title={AGENT.emptyTitle} text={AGENT.emptyText} icon="assistant">
			{#snippet action()}
				<ul class="examples">
					{#each examples as ex (ex)}
						<li><Button variant="secondary" aria-label={useExampleLabel(ex)} onclick={() => useExample(ex)}>{ex}</Button></li>
					{/each}
				</ul>
			{/snippet}
		</EmptyState>
	{:else}
		<ol class="messages">
			{#each visible as m, i (i)}
				<li class={m.role === 'user' ? 'user' : 'assistant'} class:wide={views && !!m.view}>
					<span class="who">{m.role === 'user' ? AGENT.you : AGENT.assistant}</span>
					{#if m.content !== ''}<div class="bubble" dir="auto">{m.content}</div>{/if}
					{#if m.file}<span class="who">{attachedName(m.file)}</span>{/if}
					{#if m.note}<span class="who" role="note">{m.note}</span>{/if}
					{#if views && m.view}
						<div class="view"><AnswerView root={m.view} open={i === newest} label={viewNames[i]} /></div>
					{/if}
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
	<Field id={boxId} label={AGENT.message} hint={AGENT.messageHint}>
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
	{#if documents}
		<div class="attached">
			{#if attached}
				<bdi>{attached.name}</bdi>
				<Button variant="secondary" aria-label="{AGENT.detach}: {attached.name}" disabled={busy} onclick={() => (attached = null)}>{AGENT.detach}</Button>
				<small>{AGENT.attachNotice}</small>
			{:else}
				<input
					bind:this={picker}
					type="file"
					accept=".pdf,.docx,.xlsx,.txt,.csv,.tsv,.md"
					class="kit-visually-hidden"
					tabindex="-1"
					aria-hidden="true"
					onchange={(e) => void attach(e.currentTarget)}
				/>
				<Button icon="file" disabled={busy} loading={attaching} onclick={() => picker?.click()}>{AGENT.attach}</Button>
				{#if largest !== undefined}<small>{noRoom ? AGENT.attachNoRoom : attachLimit(largest)}</small>{/if}
			{/if}
		</div>
	{/if}
	<div class="send">
		<Button type="submit" variant="primary" icon="arrow-forward" disabled={attaching} loading={busy}>{AGENT.send}</Button>
	</div>
</form>

<style>
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.panel {
		max-block-size: 32rem;
		overflow-y: auto;
		overscroll-behavior: contain;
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
	/* A reply with a view takes the whole width; its text keeps its place and size. */
	.messages li.wide {
		align-self: stretch;
		align-items: flex-end;
		max-inline-size: 100%;
	}
	.wide .bubble {
		max-inline-size: min(36rem, 90%);
	}
	.view {
		align-self: stretch;
		min-inline-size: 0;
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
	.attached {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		overflow-wrap: anywhere;
	}
	.attached small {
		flex-basis: 100%;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.send {
		display: flex;
		justify-content: flex-end;
	}
</style>
