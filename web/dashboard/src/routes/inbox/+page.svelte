<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { inbox, type InboxView } from '$lib/api/inbox';
	import { Badge, Button, EmptyState, ErrorPanel, Link, PageHeader, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { canApprove, decide, flags, hasOwnScreen, showEmpty, sourceLabel, type InboxItem } from './logic';
	import { INBOX } from './messages';

	/**
	 * Everything waiting for this person's decision, from every source. A card
	 * offers the item's own approve and reject calls; the summary can be model
	 * or visitor text, so it is rendered as plain text only.
	 */
	let view = $state<InboxView | null>(null);
	let failure = $state('');
	let refreshFailed = $state(false);
	let attempt = $state(0);
	let busy = $state<Record<string, boolean>>({});
	let notices = $state<Record<string, string>>({});

	const key = (i: InboxItem) => `${i.source}:${i.id}`;
	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		try {
			view = await inbox();
			failure = '';
			refreshFailed = false;
		} catch (e) {
			if (view) refreshFailed = true;
			else failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	async function act(i: InboxItem, approve: boolean) {
		const k = key(i);
		if (busy[k]) return;
		busy[k] = true;
		delete notices[k];
		try {
			await decide(i, approve);
		} catch (e) {
			notices[k] = message(e);
		}
		await load();
		busy[k] = false;
	}

	const staleNote = problemMessage(new Problem({ status: 409, title: '', detail: '', code: 'changeset.stale' }));
	const count = $derived(view?.items.length ?? 0);
	const title = $derived(count > 0 ? `${INBOX.title} · ${faDigits(count)}` : INBOX.title);
</script>

<PageHeader {title} description={INBOX.intro} />

{#if failure && !view}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !view}
	<Skeleton lines={6} />
{:else}
	{#if refreshFailed}<p class="quiet" role="status" data-testid="refresh-failed">{INBOX.refreshFailed}</p>{/if}
	{#if view.failed.length}<p class="quiet" data-testid="partial">{INBOX.partial}</p>{/if}
	{#if showEmpty(view)}
		<EmptyState title={INBOX.empty} text={INBOX.emptyText} icon="check-circle" />
	{:else if view.items.length}
		<ul class="list">
			{#each view.items as i (key(i))}
				{@const k = key(i)}
				<li class="card" data-testid="inbox-item">
					<div class="head">
						<Badge tone="neutral">{sourceLabel(i.source)}</Badge>
						{#if flags(i).includes('untrusted')}<Badge tone="warning">{INBOX.untrusted}</Badge>{/if}
						{#if flags(i).includes('stale')}<Badge tone="warning">{INBOX.stale}</Badge>{/if}
					</div>
					<p class="summary" dir="auto">{i.summary}</p>
					{#if flags(i).includes('stale')}<p class="sub">{staleNote}</p>{/if}
					<p class="sub">
						{INBOX.filed}: {jalali(i.created_at)}
						{#if i.expires_at}· {INBOX.expires}: {jalali(i.expires_at)}{/if}
					</p>
					{#if notices[k]}<p class="reason" role="alert">{notices[k]}</p>{/if}
					<div class="actions">
						{#if canApprove(i)}
							<Button variant="primary" disabled={busy[k]} aria-label={INBOX.actionLabel(INBOX.approve, i.summary)} onclick={() => void act(i, true)}>{INBOX.approve}</Button>
						{/if}
						{#if i.reject}
							<Button disabled={busy[k]} aria-label={INBOX.actionLabel(INBOX.reject, i.summary)} onclick={() => void act(i, false)}>{INBOX.reject}</Button>
						{/if}
						{#if hasOwnScreen(i)}
							<Link href={i.href} aria-label={INBOX.actionLabel(INBOX.open, i.summary)}>{INBOX.open}</Link>
						{/if}
					</div>
				</li>
			{/each}
		</ul>
	{/if}
{/if}

<style>
	.quiet,
	.sub {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.75rem;
	}
	.card {
		display: grid;
		gap: 0.5rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.head,
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}
	.summary {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.reason {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
