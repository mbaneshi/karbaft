<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { brief, type Brief } from '$lib/api/brief';
	import { runCommand } from '$lib/api/commands';
	import type { Call } from '$lib/api/inbox';
	import { Button, Link, Ltr } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { BRIEF as T } from '$lib/messages/brief';
	import { phrase } from '$lib/phrase';
	import { OVERVIEW } from '$lib/messages/overview';
	import { HELD_CODES, isRefusal, type HeldCode } from './inbox/logic';
	import { INBOX } from './inbox/messages';

	/**
	 * The morning brief on the dashboard home: what waits today, and at most
	 * one follow-up the owner can send or set aside. Draws nothing while the
	 * brief is off or cannot be read.
	 */
	let {
		warned = false
	}: {
		/** The page already says that nothing reaches the owner. */
		warned?: boolean;
	} = $props();

	let data = $state<Brief | null>(null);
	let busy = $state(false);
	let failure = $state('');

	async function load() {
		try {
			data = await brief();
		} catch {
			// A card already on the screen stays as it is.
		}
	}

	$effect(() => {
		void load();
	});

	const proposal = $derived(data?.proposal ?? null);
	const held = $derived(
		proposal?.held && (HELD_CODES as readonly string[]).includes(proposal.held) ? (proposal.held as HeldCode) : null
	);

	/** The rule that filed the card, in one line. */
	const why = $derived.by(() => {
		if (!proposal) return '';
		if (proposal.kind === 'lead') return phrase(T.why.lead, { days: proposal.days });
		if (proposal.kind === 'booking') return proposal.days > 0 ? T.why.tomorrow : T.why.today;
		return T.why.offer;
	});

	/** The brief's lines; the inbox's own count leaves out the card shown below. */
	const lines = $derived.by(() => {
		if (!data) return [];
		if (!data.proposal) return data.lines;
		const others = data.waiting - 1;
		return data.lines.flatMap((line) => {
			if (line.path !== '/inbox') return [line];
			return others > 0 ? [{ path: line.path, text: phrase(T.others, { n: others }) }] : [];
		});
	});

	/** Why a tap did nothing, in the owner's words. */
	function reason(e: unknown, approve: boolean): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		const code = e.error_codes?.[''] ?? '';
		if ((HELD_CODES as readonly string[]).includes(code)) return `${INBOX.held} ${INBOX.heldWhy[code as HeldCode]}`;
		// A follow-up checks its case again at the tap: a refusal means nothing left.
		return approve && code && e.status < 500 ? INBOX.notSent : problemMessage(e);
	}

	async function decide(call: Call, approve: boolean) {
		if (busy) return;
		busy = true;
		failure = '';
		try {
			if (isRefusal(await runCommand(call.command, call.input))) failure = INBOX.notSent;
			else if (data) {
				data = { ...data, proposal: null, done: approve ? 'sent' : 'set_aside', waiting: data.waiting - 1 };
				await load();
			}
		} catch (e) {
			failure = reason(e, approve);
		}
		busy = false;
	}
</script>

{#if data?.enabled}
	<section aria-labelledby="ov-brief" class="brief" data-testid="brief">
		<h2 id="ov-brief">{T.title}</h2>
		{#if lines.length}
			<ul>
				{#each lines as line (line.path + line.text)}
					<li><a href="{base}{line.path}">{line.text}</a></li>
				{/each}
			</ul>
		{:else if !proposal && !data.done}
			<p class="quiet">{T.quiet}</p>
		{/if}

		{#if !data.can_leave && !warned}
			<p class="unsent" data-testid="brief-unsent">
				{#if data.no_provider}
					{OVERVIEW.alertsOurs}
				{:else}
					<Link href="{base}/settings/notify">{OVERVIEW.alertsAsk}</Link>
				{/if}
			</p>
		{/if}

		{#if proposal}
			<div class="proposal" data-testid="brief-proposal">
				<h3>{T.proposal}</h3>
				<p class="to">
					{T.to[proposal.channel]} <bdi>{proposal.name}</bdi>
					{#if proposal.phone}<Ltr text={proposal.phone} />{/if}
				</p>
				<p class="why">{why}</p>
				<p class="text" id="ov-brief-text" dir="auto">{proposal.text}</p>
				{#if held}<p class="reason">{INBOX.held} {INBOX.heldWhy[held]}</p>{/if}
				<div class="actions">
					<Button variant="primary" disabled={busy} aria-describedby="ov-brief-text" onclick={() => void decide(proposal.approve, true)}
						>{proposal.kind === 'booking' ? T.approveBooking : INBOX.send}</Button
					>
					<Button disabled={busy} aria-describedby="ov-brief-text" onclick={() => void decide(proposal.reject, false)}
						>{INBOX.setAside}</Button
					>
					<span class="edit"><Link href="{base}/inbox#item-proposal-{proposal.id}">{T.edit}</Link></span>
				</div>
			</div>
		{/if}
		{#if data.done}<p class="done" role="status">{T.done[data.done]}</p>{/if}
		{#if failure}<p class="reason" role="alert">{failure}</p>{/if}
	</section>
{/if}

<style>
	.brief {
		margin-block-end: var(--space-gap-section);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	h3 {
		margin: 0;
		font-size: var(--font-size-md);
	}
	p {
		margin: var(--space-gap-inline) 0 0;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li a {
		display: flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	.done {
		font-weight: 600;
	}
	.edit {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		font-size: var(--font-size-sm);
	}
	.quiet,
	.why,
	.to,
	.unsent {
		color: var(--color-text-muted);
	}
	.proposal {
		margin-block-start: var(--space-gap-stack);
		padding-block-start: var(--space-gap-stack);
		border-block-start: 1px solid var(--color-border-default);
	}
	.text {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.reason {
		color: var(--color-state-danger);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-stack);
	}
</style>
