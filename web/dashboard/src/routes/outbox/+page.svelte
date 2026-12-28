<script lang="ts">
	import { tick } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { outboxFailures, retryOutbox, type OutboxFailure } from '$lib/api/outbox';
	import { Badge, Button, EmptyState, ErrorPanel, Ltr, PageHeader, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { DELIVERY_WHY } from '$lib/messages/delivery';
	import { OUTBOX, OUTBOX_RETRY_ERRORS } from '$lib/messages/outbox';
	import { problemMessage } from '$lib/messages';

	/** Messages that failed after every retry, with "send again" while the text is kept, and those that were sent and did not arrive: one card each. */
	let items = $state<OutboxFailure[]>([]);
	let total = $state(0);
	let undelivered = $state(0);
	let loaded = $state(false);
	/** Messages not sent yet: the page must not then say all arrived. */
	let waiting = $state<{ n: number; since: string | null }>({ n: 0, since: null });
	let loadError = $state('');
	let error = $state('');
	let notice = $state('');
	let busy = $state<string | null>(null);

	function message(e: unknown): string {
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		const root = e.error_codes?.[''];
		return (root && OUTBOX_RETRY_ERRORS[root]) || problemMessage(e);
	}

	async function load() {
		loadError = '';
		try {
			const r = await outboxFailures();
			items = r.items;
			total = r.total;
			undelivered = r.undelivered ?? 0;
			waiting = { n: r.waiting, since: r.waiting_since };
			loaded = true;
		} catch (e) {
			loadError = message(e);
		}
	}

	$effect(() => {
		load();
	});

	let list = $state<HTMLUListElement>();

	/** The pressed button is disabled and may go with its card: the focus goes back to that card, or the one in its place. */
	async function keepFocus(id: string, at: number) {
		await tick();
		if (document.activeElement && document.activeElement !== document.body) return;
		const same = items.findIndex((f) => f.id === id);
		const cards = list?.isConnected ? list.querySelectorAll<HTMLElement>(':scope > li') : [];
		const card = cards[same >= 0 ? same : Math.min(at, cards.length - 1)];
		(card ?? document.getElementById('main'))?.focus();
	}

	async function retry(id: string) {
		const at = items.findIndex((f) => f.id === id);
		busy = id;
		error = '';
		notice = '';
		try {
			await retryOutbox(id);
			notice = OUTBOX.retried;
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
		await keepFocus(id, at);
	}
</script>

<PageHeader title={OUTBOX.title} description={OUTBOX.intro} />

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p class="notice" role="status">{notice}</p>{/if}

{#if loaded && waiting.n > 0}
	<p class="waiting" role="status">{OUTBOX.waiting(faDigits(waiting.n), jalali(waiting.since ?? undefined))}</p>
{/if}

{#if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else if items.length === 0}
	<div data-testid="empty">
		<EmptyState title={waiting.n > 0 ? OUTBOX.waitingTitle : OUTBOX.empty} text={OUTBOX.emptyText} icon={waiting.n > 0 ? 'clock' : 'check-circle'} />
	</div>
{:else}
	{#if total}<p class="total" data-testid="total">{OUTBOX.total(total)}</p>{/if}
	{#if undelivered}<p class="total" data-testid="undelivered">{OUTBOX.undelivered(undelivered)}</p>{/if}
	<ul class="failures" bind:this={list}>
		{#each items as f (f.id)}
			<li class="card" aria-labelledby="ob-{f.id}" tabindex="-1">
				<div class="head" id="ob-{f.id}">
					<Badge tone={f.undelivered ? 'warning' : 'danger'}>{OUTBOX.channels[f.channel] ?? f.channel}</Badge>
					{#if f.undelivered}<span>{OUTBOX.notArrived}</span>{/if}
					<span>{OUTBOX.recipient}: <Ltr text={f.recipient} /></span>
				</div>
				<dl>
					<div><dt>{OUTBOX.created}</dt><dd>{jalali(f.created_at)}</dd></div>
					<div><dt>{OUTBOX.failed}</dt><dd>{jalali(f.failed_at)}</dd></div>
					<div><dt>{OUTBOX.attempts}</dt><dd>{faDigits(f.attempts)}</dd></div>
				</dl>
				{#if f.error}
					<p class="detail"><span class="label">{OUTBOX.error}:</span> <Ltr code text={f.error} /></p>
				{/if}
				{#if f.why && DELIVERY_WHY[f.why]}
					<p class="detail"><span class="label">{OUTBOX.reason}:</span> {DELIVERY_WHY[f.why]}</p>
				{/if}
				{#if f.undelivered}
					<p class="muted">{OUTBOX.noResend}</p>
				{:else if f.retryable}
					<Button loading={busy === f.id} disabled={busy !== null && busy !== f.id} onclick={() => retry(f.id)}>{OUTBOX.retry}</Button>
				{:else}
					<p class="muted">{OUTBOX.expired}</p>
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<style>
	.waiting {
		margin: 0 0 var(--space-gap-stack);
	}
	.total {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
	.failures {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.card:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		font-weight: 600;
	}
	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
		font-size: var(--font-size-sm);
	}
	dl div {
		display: contents;
	}
	dt {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
	}
	.detail {
		margin: 0;
		font-size: var(--font-size-sm);
		overflow-wrap: anywhere;
	}
	.label,
	.muted {
		color: var(--color-text-muted);
	}
	.muted {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		color: var(--color-state-success);
	}
</style>
