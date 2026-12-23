<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { brief, type Brief } from '$lib/api/brief';
	import { runCommand } from '$lib/api/commands';
	import type { Call } from '$lib/api/inbox';
	import { Button, Link, Ltr, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { BRIEF as T } from '$lib/messages/brief';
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
			data = null;
		}
	}

	$effect(() => {
		void load();
	});

	const proposal = $derived(data?.proposal ?? null);
	const held = $derived(
		proposal?.held && (HELD_CODES as readonly string[]).includes(proposal.held) ? (proposal.held as HeldCode) : null
	);

	async function decide(call: Call, approve: boolean) {
		if (busy) return;
		busy = true;
		failure = '';
		try {
			if (isRefusal(await runCommand(call.command, call.input))) failure = INBOX.notSent;
			else if (approve) toasts.show(T.sent, 'success');
		} catch (e) {
			// The card checks its case again at the tap: a refusal means nothing left.
			if (e instanceof Problem) failure = approve && e.status < 500 ? INBOX.notSent : problemMessage(e);
			else failure = NETWORK_ERROR;
		}
		await load();
		busy = false;
	}
</script>

{#if data?.enabled}
	<section aria-labelledby="ov-brief" class="brief" data-testid="brief">
		<h2 id="ov-brief">{T.title}</h2>
		{#if data.lines.length}
			<ul>
				{#each data.lines as line (line.path + line.text)}
					<li><a href="{base}{line.path}">{line.text}</a></li>
				{/each}
			</ul>
		{:else if !proposal}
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
					{T.to}: <bdi>{proposal.name}</bdi>
					{#if proposal.phone}<Ltr text={proposal.phone} />{/if}
				</p>
				<p class="text" id="ov-brief-text" dir="auto">{proposal.text}</p>
				{#if held}<p class="reason">{INBOX.held} {INBOX.heldWhy[held]}</p>{/if}
				<div class="actions">
					<Button variant="primary" disabled={busy} aria-describedby="ov-brief-text" onclick={() => void decide(proposal.approve, true)}
						>{INBOX.send}</Button
					>
					<Button disabled={busy} aria-describedby="ov-brief-text" onclick={() => void decide(proposal.reject, false)}
						>{INBOX.setAside}</Button
					>
				</div>
			</div>
		{/if}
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
	.quiet,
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
