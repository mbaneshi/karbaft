<script lang="ts">
	import { DIR } from '$lib/i18n';
	import { onMount, tick, type Snippet } from 'svelte';
	import { chat, conversation } from '$lib/api/agent';
	import { getSettings } from '$lib/api/settings';
	import { siteInfo } from '$lib/api/site';
	import { uploadFile } from '$lib/api/storage';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import Button from '../Button.svelte';
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Field from '../Field.svelte';
	import FilePicker from '../FilePicker.svelte';
	import { AGENT, AGENT_EXAMPLES, attachLimit, attachedName, documentNote, documentTooLarge, readPages, readStart, useExampleLabel, viewNth } from '$lib/messages/agent';
	import { faDigits } from '../digits';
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
 * under its text (catalog pattern `answer-view`). A site with `ai.pictures`
 * on can attach up to two pictures, kept as private files. Where the server
 * says so (`documents` of site info), one document can go with a message too.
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
		placed = $bindable([]),
		under,
		current = $bindable(null),
		placedRecords = $bindable([]),
		readonly = false,
		records,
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
		/** Draws a proposal under the reply that made it (given its changeset id). */
		under?: Snippet<[string]>;
		/** The changeset ids now drawn under a reply; the screen shows the others itself. */
		placed?: string[];
		/** The id of the conversation on screen; null before the first turn. */
		current?: string | null;
		/** Draws the records a reply proposed (given their proposal ids) under it. */
		records?: Snippet<[string[]]>;
		/** The proposal ids now drawn under a reply. */
		placedRecords?: string[];
		/** Earlier messages only: no examples and no message box. */
		readonly?: boolean;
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
	let attachedDoc = $state<{ id: string; name: string } | null>(null);
	let readingDoc = $state(false);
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
	/** The site reads pictures: the switch is on and the model is online. */
	let pictures = $state(false);
	let attached = $state<{ id: string; name: string }[]>([]);
	let attaching = $state(false);
	/** The name beside the file button: the newest picture still attached, none once they are gone. */
	let picked = $derived(attached.at(-1)?.name ?? '');
	/** A touch keyboard has no Shift+Enter: there Enter is a new line and the button sends. */
	let touch = $state(false);
	let seconds = $state(0);
	let box = $state<HTMLTextAreaElement>();
	let list = $state<HTMLOListElement>();
	let waiting = $state<HTMLParagraphElement>();

	$effect(() => {
		if (!busy) return;
		seconds = 0;
		const started = setInterval(() => seconds++, 1000);
		return () => clearInterval(started);
	});

	// The box is as tall as its text, up to the limit in the style.
	$effect(() => {
		void text;
		if (!box) return;
		box.style.blockSize = 'auto';
		if (box.scrollHeight) box.style.blockSize = `${box.scrollHeight + box.offsetHeight - box.clientHeight}px`;
	});

	/** The newest message, or the status line while a turn runs, clear of the line that stays at the bottom. */
	async function follow() {
		await tick();
		(waiting ?? list?.lastElementChild)?.scrollIntoView?.({ block: 'nearest' });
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

	async function attachDocument(input: HTMLInputElement) {
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		readingDoc = true;
		failure = '';
		try {
			// The limit follows the free memory, so it is asked again.
			await offerDocuments();
			if (noRoom || (largest !== undefined && file.size > largest)) {
				failure = noRoom ? AGENT.attachNoRoom : documentTooLarge(largest!);
				return;
			}
			const stored = await uploadFile(file, undefined, undefined, 'file', true);
			attachedDoc = { id: stored.id, name: file.name };
		} catch (e) {
			failure = message(e);
		} finally {
			readingDoc = false;
		}
	}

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
			const stored = await uploadFile(file, undefined, undefined, 'file', true);
			attached = [...attached, { id: stored.id, name: file.name }];
		} catch (e) {
			failure = message(e);
			picked = attached.at(-1)?.name ?? '';
		} finally {
			attaching = false;
		}
	}

	/**
	 * Which reply made which proposal. The read of a conversation does not say,
	 * so the browser keeps it, for as long as it keeps the conversation id: the
	 * reply's position among the replies, and the two ids. Never any text.
	 */
	let links = $state<Record<number, string>>({});
	let rows = $state<Record<number, string[]>>({});
	const linkKey = $derived(storageKey ? `${storageKey}.proposals` : null);
	const replies = $derived(visible.filter((m) => m.role === 'assistant'));
	const proposalOf = (m: ChatMessage): string | undefined => (under ? links[replies.indexOf(m)] : undefined);
	const recordsOf = (m: ChatMessage): string[] | undefined => (records ? rows[replies.indexOf(m)] : undefined);
	$effect(() => {
		placed = visible.flatMap((m) => (m.role === 'assistant' ? (proposalOf(m) ?? []) : []));
		placedRecords = visible.flatMap((m) => (m.role === 'assistant' ? (recordsOf(m) ?? []) : []));
	});

	function readLinks(conversationId: string) {
		try {
			const kept = JSON.parse(sessionStorage.getItem(linkKey!) ?? 'null');
			if (kept?.conversation === conversationId) {
				links = kept.at;
				rows = kept.rows ?? {};
			}
		} catch {
			// an unreadable entry: the cards stand where the screen puts them
		}
	}

	onMount(async () => {
		void offerDocuments();
		void readSwitch();
		touch = window.matchMedia?.('(pointer: coarse)').matches ?? false;
		const id = storageKey ? sessionStorage.getItem(storageKey) : null;
		if (!id) return;
		try {
			readLinks(id);
			messages = (await conversation(id)).messages;
			conversationId = id;
		} catch (e) {
			if (e instanceof Problem && e.code === 'agent.conversation_not_found') sessionStorage.removeItem(storageKey!);
			else failure = message(e);
		}
	});

	async function send() {
		const t = text.trim();
		// One turn at a time: what is written while one runs waits in the box.
		if (!t || busy) return;
		busy = true;
		failure = '';
		const doc = attachedDoc;
		const carried = attached;
		const ids = carried.map((a) => a.id);
		const sent: Shown = { role: 'user', content: t, ...(ids.length ? { pictures: ids } : {}), ...(doc ? { file: doc.name } : {}) };
		messages = [...messages, sent];
		text = '';
		attachedDoc = null;
		attached = [];
		void follow();
		let answered = false;
		try {
			const options = { ...(views ? { views: true } : {}), ...(ids.length ? { attachments: ids } : {}), ...(doc ? { document: doc.id } : {}) };
			const r = views || ids.length || doc ? await chat(t, conversationId, context, options) : await chat(t, conversationId, context);
			answered = true;
			conversationId = r.conversation_id;
			if (storageKey) sessionStorage.setItem(storageKey, r.conversation_id);
			const note = partRead(r.document);
			messages = [...messages, { role: 'assistant', content: r.reply, ...(r.view ? { view: r.view } : {}), ...(note ? { note } : {}) }];
			if ((r.changeset_id || r.proposal_ids?.length) && r.reply !== '') {
				if (r.changeset_id) links[replies.length - 1] = r.changeset_id;
				if (r.proposal_ids?.length) rows[replies.length - 1] = r.proposal_ids;
				if (linkKey) sessionStorage.setItem(linkKey, JSON.stringify({ conversation: r.conversation_id, at: links, rows }));
			}
			if (r.changeset_id) await onproposal?.(r.changeset_id);
			void follow();
		} catch (e) {
			failure = message(e);
			if (!answered) {
				messages = messages.slice(0, -1);
				// A refused turn keeps its pictures, so they need not be chosen again,
				// except one the model cannot read: sending it again would fail again.
				attached = e instanceof Problem && e.code === 'ai.picture_unreadable' ? [] : carried;
				text = text.trim() ? `${t}\n${text}` : t;
				// A refused turn keeps its document, so it need not be chosen again.
				attachedDoc = doc;
			}
		} finally {
			busy = false;
			if (doc) void offerDocuments();
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey && !e.isComposing && !touch) {
			e.preventDefault();
			void send();
		}
	}

	async function useExample(t: string) {
		text = t;
		await tick();
		document.getElementById(boxId)?.focus();
	}

	$effect(() => {
		current = conversationId;
	});

	/**
	 * Shows an earlier conversation and carries on in it. The one on screen
	 * stays until the other has loaded; what is in the box stays.
	 */
	export async function open(id: string): Promise<boolean> {
		if (busy) return false;
		busy = true;
		failure = '';
		try {
			const found = (await conversation(id)).messages;
			links = {};
			rows = {};
			if (linkKey) readLinks(id);
			messages = found;
			conversationId = id;
			if (storageKey) sessionStorage.setItem(storageKey, id);
			return true;
		} catch (e) {
			failure = message(e);
			return false;
		} finally {
			busy = false;
		}
	}

	/** Forgets the conversation (and its stored id) and shows the examples again. */
	export function startOver() {
		if (storageKey) sessionStorage.removeItem(storageKey);
		if (linkKey) sessionStorage.removeItem(linkKey);
		links = {};
		rows = {};
		conversationId = null;
		messages = [];
		attachedDoc = null;
		attached = [];
		failure = '';
	}
</script>

<section class="conversation" class:panel={variant === 'panel'} aria-labelledby="{idPrefix}-conversation">
	<h2 id="{idPrefix}-conversation" class="kit-visually-hidden">{label}</h2>
	{#if visible.length === 0 && !busy}
		{#if !readonly}
		<EmptyState title={AGENT.emptyTitle} text={AGENT.emptyText} icon="assistant">
			{#snippet action()}
				<ul class="examples">
					{#each examples as ex (ex)}
						<li><Button variant="secondary" aria-label={useExampleLabel(ex)} onclick={() => useExample(ex)}>{ex}</Button></li>
					{/each}
				</ul>
			{/snippet}
		</EmptyState>
		{/if}
	{:else}
		<ol class="messages" bind:this={list}>
			{#each visible as m, i (i)}
				{@const made = m.role === 'assistant' ? proposalOf(m) : undefined}
				{@const filed = m.role === 'assistant' ? recordsOf(m) : undefined}
				<li class={m.role === 'user' ? 'user' : 'assistant'} class:wide={(views && !!m.view) || !!made || !!filed}>
					<span class="who">{m.role === 'user' ? AGENT.you : AGENT.assistant}</span>
					{#if m.content !== ''}<div class="bubble" dir="auto">{m.content}</div>{/if}
					{#if m.file}<span class="who">{attachedName(m.file)}</span>{/if}
					{#if m.note}<span class="who" role="note">{m.note}</span>{/if}
					{#if m.pictures?.length}<span class="who">{AGENT.pictureAttached}</span>{/if}
					{#if views && m.view}
						<div class="view"><AnswerView root={m.view} open={i === newest} label={viewNames[i]} /></div>
					{/if}
					{#if made}
						<div class="view">{@render under!(made)}</div>
					{/if}
					{#if filed}
						<div class="view">{@render records!(filed)}</div>
					{/if}
				</li>
			{/each}
		</ol>
	{/if}
	{#if busy}
		<p class="thinking" bind:this={waiting}>
			<span role="status">{AGENT.thinking}</span>
			<span class="seconds" aria-hidden="true">{faDigits(seconds)} {AGENT.secondsUnit}</span>
		</p>
	{/if}
	{#if failure}<ErrorPanel message={failure} />{/if}
</section>

{#if !readonly}
<form
	class="composer"
	class:stuck={variant === 'screen' && visible.length > 0}
	onsubmit={(e) => {
		e.preventDefault();
		box?.focus();
		void send();
	}}
>
	<Field id={boxId} label={AGENT.message} hint={touch ? AGENT.messageHintTouch : AGENT.messageHint}>
		{#snippet control({ id, describedby })}
			<!-- One line: room at its start for an attach button, then the text, then send. -->
			<div class="line">
				{#if documents && !attachedDoc}
					<input
						bind:this={picker}
						type="file"
						accept=".pdf,.docx,.xlsx,.txt,.csv,.tsv,.md"
						class="kit-visually-hidden"
						tabindex="-1"
						aria-hidden="true"
						onchange={(e) => void attachDocument(e.currentTarget)}
					/>
					<Button icon="file" disabled={busy} loading={readingDoc} onclick={() => picker?.click()}>{AGENT.attach}</Button>
				{/if}
				<!-- While empty the interface's direction, so the caret and the placeholder start where its words do; then the text decides. -->
				<textarea
					bind:this={box}
					{id}
					class="kit-input"
					rows="1"
					dir={text.trim() ? 'auto' : DIR}
					aria-describedby={describedby}
					placeholder={AGENT.message}
					bind:value={text}
					{onkeydown}
				></textarea>
				<Button type="submit" variant="primary" icon="arrow-forward" disabled={readingDoc || attaching} loading={busy}>{AGENT.send}</Button>
			</div>
		{/snippet}
	</Field>
	{#if documents}
		<div class="attached-doc">
			{#if attachedDoc}
				<bdi>{attachedDoc.name}</bdi>
				<Button variant="secondary" aria-label="{AGENT.detach}: {attachedDoc.name}" disabled={busy} onclick={() => (attachedDoc = null)}>{AGENT.detach}</Button>
				<small>{AGENT.attachNotice}</small>
			{:else if largest !== undefined}
				<small>{noRoom ? AGENT.attachNoRoom : attachLimit(largest)}</small>
			{/if}
		</div>
	{/if}
	{#if pictures}
		<div class="attach">
			<FilePicker
				id="{idPrefix}-picture"
				bind:name={picked}
				label={AGENT.attachPicture}
				accept="image/jpeg,image/png,image/webp,image/gif"
				hint={AGENT.pictureNotice}
				disabled={busy || attaching || attached.length >= 2}
				onpick={attach}
			/>
			{#if attaching}<p class="thinking" role="status">{AGENT.pictureAttaching}</p>{/if}
			{#if attached.length}
				<ul class="attached">
					{#each attached as a (a.id)}
						<li>
							<bdi>{a.name}</bdi>
							<Button variant="secondary" aria-label="{AGENT.detachPicture}: {a.name}" disabled={busy} onclick={() => (attached = attached.filter((x) => x.id !== a.id))}
								>{AGENT.detachPicture}</Button
							>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
	{/if}
</form>
{/if}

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
	.messages li,
	.thinking {
		scroll-margin-block-end: 9rem;
	}
	.composer {
		display: flex;
		flex-direction: column;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.composer.stuck {
		position: sticky;
		inset-block-end: 0;
		z-index: 1;
		padding: var(--space-gap-inline);
	}
	.attached-doc {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-inline);
		overflow-wrap: anywhere;
	}
	.attached-doc small {
		flex-basis: 100%;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	/* The line says what it is in its placeholder; the label stays for a screen reader. */
	.composer :global(label) {
		position: absolute;
		inline-size: 1px;
		block-size: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
	/* On a narrow screen the line stays one line tall; the key hint is still read out. */
	@media (max-width: 40rem) {
		.composer :global(.kit-field .hint) {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}
	.composer :global(.kit-field) {
		margin-block-end: 0;
	}
	.line {
		display: flex;
		align-items: flex-end;
		gap: var(--space-gap-inline);
	}
	textarea.kit-input {
		flex: 1;
		min-inline-size: 0;
		max-block-size: 10rem;
		padding-block: 0.5rem;
		resize: none;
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
	.attach {
		margin-block-start: var(--space-gap-stack);
	}
	.seconds {
		margin-inline-start: 0.5rem;
		font-variant-numeric: tabular-nums;
	}
</style>
