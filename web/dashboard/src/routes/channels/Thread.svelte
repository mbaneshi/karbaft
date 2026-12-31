<script lang="ts">
	import { base } from '$app/paths';
	import { Button, ErrorPanel, Link, Skeleton } from '$lib/components';
	import { MAX_BODY_CHARS, channelsMarkRead, channelsReply, channelsThread, type ThreadView } from '$lib/api/channels';
	import { jalali } from '$lib/jalali';
	import { CHANNELS } from '$lib/messages/channels';
	import { message, outcome, refusalLine, tick } from './logic';
	import { phrase } from '$lib/phrase';

	/** One conversation: its messages with their real stages, and the box to answer from. */
	let { threadId, changed = () => {} }: { threadId: string; changed?: () => void } = $props();

	let view = $state<ThreadView | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	let body = $state('');
	let busy = $state(false);
	let note = $state('');
	let seq = 0;

	async function load() {
		const mine = ++seq;
		failure = '';
		try {
			const got = await channelsThread(threadId);
			if (mine !== seq) return;
			view = got;
			if (got.thread.unread > 0) {
				await channelsMarkRead(threadId);
				changed();
			}
		} catch (e) {
			if (mine === seq) failure = message(e);
		}
	}
	$effect(() => {
		void threadId;
		void attempt;
		view = null;
		note = '';
		void load();
	});

	async function send(e: Event) {
		e.preventDefault();
		if (busy || !body.trim()) return;
		busy = true;
		note = '';
		try {
			const r = await channelsReply(threadId, body.trim());
			note = outcome(r) || CHANNELS.sent;
			if (!r.refused) body = '';
			await load();
			changed();
		} catch (err) {
			note = message(err);
		} finally {
			busy = false;
		}
	}
</script>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !view}
	<Skeleton />
{:else}
	<header>
		<strong>
			{#if view.contact}
				<Link href={`${base}/e/crm_contact/${view.contact.id}`}>{view.contact.name ?? CHANNELS.unnamedContact}</Link>
			{:else}
				<bdi dir="ltr">{view.thread.address_masked}</bdi>
			{/if}
		</strong>
		{#if !view.contact && view.contacts_on}<small>{CHANNELS.contactRemoved}</small>{/if}
		<small>{CHANNELS.channels[view.thread.channel] ?? view.thread.channel}{#if view.contact}{' · '}<bdi dir="ltr">{view.thread.address_masked}</bdi>{/if}</small>
	</header>
	{#if view.messages.length === 0}
		<p>{CHANNELS.noMessages}</p>
	{:else}
		<ol>
			{#each view.messages as m (m.id)}
				{@const t = tick(m.stage)}
				<li class={m.direction}>
					<p dir="auto">{m.body}</p>
					<small>
						{jalali(m.at)}
						{#if m.direction === 'out'}
							<span class="tick {t.tone}" title={m.stage ? CHANNELS.stages[m.stage] : ''}>{t.mark}</span>
							{#if m.stage}<span>{CHANNELS.stages[m.stage]}</span>{/if}
						{/if}
						{#if m.refused}<span class="bad">{refusalLine(m.refused)}</span>{/if}
					</small>
				</li>
			{/each}
		</ol>
	{/if}
	<form onsubmit={send}>
		<label for="channels-body">{CHANNELS.message}</label>
		<textarea id="channels-body" class="kit-input" rows="2" dir="auto" maxlength={MAX_BODY_CHARS} aria-describedby="channels-body-count" bind:value={body}></textarea>
		<small id="channels-body-count" aria-live="polite">{phrase(CHANNELS.count, { n: body.length, max: MAX_BODY_CHARS })}</small>
		{#if note}<p role="status">{note}</p>{/if}
		<Button type="submit" variant="primary" disabled={busy || !body.trim()}>{busy ? CHANNELS.sending : CHANNELS.send}</Button>
	</form>
{/if}

<style>
	header {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding-block-end: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	ol {
		list-style: none;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	li {
		max-inline-size: 85%;
		padding: var(--space-gap-inline);
		border-radius: var(--radius-md);
		background: var(--color-surface-raised);
	}
	li.out {
		align-self: flex-end;
		border: 1px solid var(--color-border-default);
	}
	li p {
		margin: 0;
		white-space: pre-wrap;
	}
	small {
		color: var(--color-text-muted);
	}
	.tick {
		font-weight: 700;
	}
	.ok {
		color: var(--color-state-success);
	}
	.warn {
		color: var(--color-state-warning);
	}
	.bad {
		color: var(--color-state-danger);
	}
	form {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	textarea {
		resize: none;
	}
</style>
