<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { chat, conversation } from '$lib/api/agent';
	import { getSettings } from '$lib/api/settings';
	import { uploadFile } from '$lib/api/storage';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import Button from '../Button.svelte';
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Field from '../Field.svelte';
	import FilePicker from '../FilePicker.svelte';
	import { AGENT, AGENT_EXAMPLES, useExampleLabel, viewNth } from '$lib/messages/agent';
	import { problemMessage } from '$lib/messages';
	import type { ChatContext, ChatMessage } from '$lib/types';
	import AnswerView from '$lib/view/AnswerView.svelte';

	/**
	 * The conversation with the assistant (catalog pattern `conversation`):
	 * the messages, example requests while it is empty, a "thinking" line, the
	 * error panel and the message box. One turn is `POST /v1/agent/chat`; a
	 * turn that proposes a change hands its changeset id to `onproposal`, and
	 * the screen decides where the proposal is shown. Used by the assistant
	 * screen and by the page editor (with the page as `context`). With `views`
	 * a turn says it can draw a view, and a reply that carries one gets it
	 * under its text (catalog pattern `answer-view`). A site with `ai.pictures`
	 * on can attach up to two pictures, kept as private files.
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
	let messages = $state<ChatMessage[]>([...initial]);
	let text = $state('');
	// svelte-ignore state_referenced_locally
	let failure = $state(error);
	let conversationId = $state<string | null>(null);
	/** The site reads pictures: the switch is on and the model is online. */
	let pictures = $state(false);
	let attached = $state<{ id: string; name: string }[]>([]);
	let attaching = $state(false);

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

	/** Without the right to read settings there is simply no attach button. */
	async function readSwitch() {
		try {
			const { value } = await getSettings('ai');
			pictures = value.pictures === true && (value.mode ?? 'online') === 'online';
		} catch {
			pictures = false;
		}
	}

	async function attach(file: File | null) {
		if (!file || attached.length >= 2) return;
		attaching = true;
		failure = '';
		try {
			const stored = await uploadFile(file);
			attached = [...attached, { id: stored.id, name: file.name }];
		} catch (e) {
			failure = message(e);
		} finally {
			attaching = false;
		}
	}

	onMount(async () => {
		void readSwitch();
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
		const ids = sent.map((a) => a.id);
		messages = [...messages, { role: 'user', content: t, ...(ids.length ? { pictures: ids } : {}) }];
		text = '';
		attached = [];
		try {
			const options = { ...(views ? { views: true } : {}), ...(ids.length ? { attachments: ids } : {}) };
			const r = views || ids.length ? await chat(t, conversationId, context, options) : await chat(t, conversationId, context);
			conversationId = r.conversation_id;
			if (storageKey) sessionStorage.setItem(storageKey, r.conversation_id);
			messages = [...messages, { role: 'assistant', content: r.reply, ...(r.view ? { view: r.view } : {}) }];
			if (r.changeset_id) await onproposal?.(r.changeset_id);
		} catch (e) {
			failure = message(e);
			// A refused turn keeps its pictures, so they need not be chosen again.
			attached = sent;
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
		document.getElementById(boxId)?.focus();
	}

	/** Forgets the conversation (and its stored id) and shows the examples again. */
	export function startOver() {
		if (storageKey) sessionStorage.removeItem(storageKey);
		conversationId = null;
		messages = [];
		attached = [];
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
					{#if m.pictures?.length}<span class="who">{AGENT.attached}</span>{/if}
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
	{#if pictures}
		<FilePicker
			id="{idPrefix}-picture"
			label={AGENT.attach}
			accept="image/jpeg,image/png,image/webp,image/gif"
			hint={AGENT.attachNotice}
			disabled={busy || attaching || attached.length >= 2}
			onpick={attach}
		/>
		{#if attaching}<p class="thinking" role="status">{AGENT.attaching}</p>{/if}
		{#if attached.length}
			<ul class="attached">
				{#each attached as a (a.id)}
					<li>
						<bdi>{a.name}</bdi>
						<Button variant="secondary" aria-label="{AGENT.detach}: {a.name}" disabled={busy} onclick={() => (attached = attached.filter((x) => x.id !== a.id))}
							>{AGENT.detach}</Button
						>
					</li>
				{/each}
			</ul>
		{/if}
	{/if}
	<div class="send">
		<Button type="submit" variant="primary" icon="arrow-forward" loading={busy} disabled={attaching}>{AGENT.send}</Button>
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
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	.attached li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		overflow-wrap: anywhere;
	}
	.send {
		display: flex;
		justify-content: flex-end;
	}
</style>
