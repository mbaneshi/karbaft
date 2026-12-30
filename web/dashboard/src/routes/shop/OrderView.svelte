<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { COMMA } from '$lib/i18n';
	import { onMount } from 'svelte';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { runCommand } from '$lib/api/commands';
	import { getEntity, revisions as fetchRevisions } from '$lib/api/entities';
	import { Badge, Button, DatePicker, Dialog, EmptyState, ErrorPanel, Link, Ltr, PageHeader, Skeleton, Stepper, TextField, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { siteToday } from '$lib/siteDay';
	import { jalali } from '$lib/jalali';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { ownCurrency, showAmount } from '$lib/money';
	import type { EntityRow, Revision } from '$lib/types';
	import { ORDERS, SHOP } from './messages';
	import { claimsOf, refusal } from './orderData';
	import {
		backTo,
		canCancel,
		canUnpay,
		cancelledFrom,
		changes,
		linesOf,
		methodOf,
		moneyCase,
		movesFrom,
		moneyWord,
		numberOf,
		paymentOf,
		stateOf,
		stateWord,
		STEPS,
		takesPayment,
		text,
		timeline,
		type Step
	} from './orders';
	import { refreshWaiting } from './waiting.svelte';

	/**
	 * One order: what to do next (only the moves the order's commands allow),
	 * how it is being paid, what was bought, who bought it and what happened.
	 * The buyer's details are shown here and nowhere else: not in the address,
	 * the page title, a message or the browser's storage.
	 */
	let { id }: { id: string } = $props();

	let row = $state<EntityRow | null>(null);
	let revisions = $state<Revision[] | null>([]);
	let claims = $state<EntityRow[] | null>([]);
	let writer = $state(false);
	let denied = $state<'forbidden' | 'off' | null>(null);
	let failure = $state('');
	/** Why the last action did not happen, in words. */
	let refused = $state('');
	let busy = $state('');
	let asking = $state<'pay' | 'send' | 'delivered' | 'cancel' | 'return' | 'nothing' | 'unstep' | 'unpay' | null>(null);
	let day = $state<string | null>(null);
	let dayError = $state('');
	/** Today where the site is: the latest day a return can carry. */
	let latest = $state<string>();
	let reason = $state('');
	let reasonError = $state('');
	let tracking = $state('');
	let trackingError = $state('');

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		try {
			const [order, who] = await Promise.all([getEntity('shop_order', id), me()]);
			writer = allowed(who.perms, 'shop_order:write');
			// The history and the claims are beside the order: without them it still shows.
			const [revs, said] = await Promise.all([
				fetchRevisions('shop_order', id).catch(() => null),
				claimsOf(id, text(order.data.placed_at)).catch(() => null)
			]);
			revisions = revs;
			claims = said;
			row = order;
		} catch (e) {
			denied = refusal(e);
			if (!denied) failure = message(e);
		}
	}
	onMount(load);

	const data = $derived(row?.data ?? {});
	/** An order is shown in the currency it states, never the site's. */
	const amount = (n: number) => showAmount(n, ownCurrency(data));
	const standing = $derived(stateOf(data));
	const moves = $derived(movesFrom(standing));
	const lines = $derived(linesOf(data));
	const title = $derived(row ? ORDERS.order(numberOf(data)) : ORDERS.orders);
	const steps = STEPS.map((s) => ({ id: s, label: stateWord(s) }));
	const moments = $derived(row ? timeline(revisions ?? [], claims ?? [], data) : []);
	/** A card order that would be sent before its money is confirmed. */
	const unpaidCard = $derived(methodOf(data) === 'card' && takesPayment(data));
	/** The money is the first thing to settle for a card order; at the door it comes last. */
	// A new order is confirmed first: until then its buyer has been shown no card.
	const payFirst = $derived(takesPayment(data) && (standing !== 'new' || paymentOf(data) === 'claimed') && (methodOf(data) === 'card' || moves.length === 0));

	async function run(command: string, input: Record<string, unknown>) {
		if (busy) return;
		busy = command;
		refused = '';
		reasonError = '';
		dayError = '';
		trackingError = '';
		try {
			// What the screen shows goes with the action: it is done only while that holds.
			await runCommand(command, { id, ...input, seen_state: standing, seen_payment: paymentOf(data) });
			asking = null;
			reason = '';
			toasts.show(ORDERS.moved, 'success');
			await load();
			refreshWaiting();
		} catch (e) {
			const codes = e instanceof Problem ? (e.error_codes ?? {}) : {};
			if (codes['/reason']) {
				reasonError = command === 'shop_order.step_back' ? ORDERS.backReasonRequired : ORDERS.reasonRequired;
			} else if (codes['/tracking_code'] === 'maxLength') {
				trackingError = ORDERS.trackingLong;
			} else if (codes['/day']) {
				dayError = ORDERS.dayWrong;
			} else {
				asking = null;
				// Someone else moved it, or the move is not allowed any more: show where it stands now.
				const moved = codes['/seen_state'] === 'stale';
				const stale = moved || codes['/state'] === 'move' || codes['/id'] === 'move' || (e instanceof Problem && e.code === 'entity.conflict');
				const before = data;
				if (stale) await load();
				const what = moved ? changes(before, data) : [];
				refused = what.length ? ORDERS.changed(what.join('؛ ')) : stale ? ORDERS.stale : message(e);
			}
		} finally {
			busy = '';
		}
	}

	const move = (to: Exclude<Step, 'new'>) => {
		if (to === 'sent') ((tracking = ''), (trackingError = ''), (asking = 'send'));
		else if (to === 'delivered') asking = 'delivered';
		else void run('shop_order.set_state', { state: to });
	};
	function cancel(e?: SubmitEvent) {
		e?.preventDefault();
		if (!reason.trim()) {
			reasonError = ORDERS.reasonRequired;
			return;
		}
		void run('shop_order.cancel', { reason: reason.trim() });
	}

	function askBack(what: 'unstep' | 'unpay') {
		reason = '';
		reasonError = '';
		asking = what;
	}
	function goBack(e?: SubmitEvent) {
		e?.preventDefault();
		if (!reason.trim()) {
			reasonError = ORDERS.backReasonRequired;
			return;
		}
		void run('shop_order.step_back', { step: asking === 'unpay' ? 'payment' : 'state', reason: reason.trim() });
	}
	const previous = $derived(backTo(data));
	const backWord = $derived(previous ? stateWord(previous) : '');

	function askReturn() {
		day = null;
		dayError = '';
		asking = 'return';
		// A day the person has picked meanwhile stays.
		void siteToday().then((d) => {
			latest = d ?? undefined;
			day ??= d;
		});
	}
	async function returnMoney() {
		busy = 'day';
		day ??= await siteToday();
		busy = '';
		if (asking !== 'return') return;
		if (!day) {
			dayError = ORDERS.dayWrong;
			return;
		}
		void run('shop_order.close_money', { outcome: 'returned', day });
	}
	const stateTone = $derived(standing === 'cancelled' ? 'danger' : standing === 'delivered' ? 'success' : standing === 'new' ? 'info' : 'neutral');
	const moneyTone = $derived(moneyCase(data) || paymentOf(data) === 'claimed' ? 'warning' : paymentOf(data) === 'paid' ? 'success' : 'neutral');
	/** What cancelling leaves to do about money. */
	const cancelText = $derived(
		[ORDERS.cancelText, paymentOf(data) === 'claimed' ? ORDERS.cancelClaimed : '', paymentOf(data) === 'paid' ? ORDERS.cancelPaid : ''].filter(Boolean).join(' ')
	);
</script>

{#snippet pay(variant: 'primary' | 'secondary')}
	<Button {variant} icon="wallet" loading={busy === 'shop_order.confirm_payment'} disabled={!!busy} onclick={() => (asking = 'pay')}>
		{ORDERS.confirmPayment}
	</Button>
{/snippet}

{#snippet back()}<Link href="{base}/shop/orders">{ORDERS.back}</Link>{/snippet}

{#if denied === 'forbidden'}
	<PageHeader {title} actions={back} />
	<EmptyState title={ORDERS.noAccess} text={ORDERS.noAccessText} icon="user" />
{:else if denied}
	<PageHeader {title} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader {title} actions={back} />
	<ErrorPanel message={failure} onretry={load} />
{:else if !row}
	<Skeleton lines={8} />
{:else}
	<PageHeader {title} description={jalali(text(data.placed_at))} actions={back} />
	<p class="badges">
		<Badge tone={stateTone}>{stateWord(standing)}</Badge>
		<Badge tone={moneyTone}>{moneyWord(data)}</Badge>
	</p>

	<div class="layout">
		<div class="column side">
			<section class="card" aria-labelledby="o-next">
				<h2 id="o-next">{ORDERS.next}</h2>
				<Stepper
					label={ORDERS.stepsLabel}
					{steps}
					current={standing === 'cancelled' ? cancelledFrom(revisions ?? []) : standing}
					stopped={standing === 'cancelled' ? ORDERS.cancelled : undefined}
				/>
				{#if standing === 'cancelled'}
					{#if text(data.cancel_reason)}<p>{ORDERS.cancelReason(text(data.cancel_reason))}</p>{/if}
					{#if moneyCase(data) === 'claimed'}<p class="warn">{ORDERS.claimNote}</p>{/if}
					{#if moneyCase(data) === 'paid'}<p class="warn">{ORDERS.refundNote}</p>{/if}
				{/if}
				{#if refused}<p class="warn" role="alert">{refused}</p>{/if}
				<Write>
				{#if !writer}
					<p class="muted">{ORDERS.readOnly}</p>
				{:else}
					{#if unpaidCard && standing !== 'new'}<p class="warn">{ORDERS.notPaidYet}</p>{/if}
					{#if takesPayment(data) || moves.length || canCancel(standing)}
						<div class="actions">
							{#if payFirst}{@render pay('primary')}{/if}
							{#each moves as to, i (to)}
								<Button
									variant={i === 0 && !payFirst ? 'primary' : 'secondary'}
									loading={busy === 'shop_order.set_state' && i === 0}
									disabled={!!busy}
									onclick={() => move(to)}
								>
									{ORDERS.move[to]}
								</Button>
							{/each}
							{#if takesPayment(data) && !payFirst}{@render pay('secondary')}{/if}
							{#if canCancel(standing)}
								<Button variant="quiet" disabled={!!busy} onclick={() => ((reason = ''), (reasonError = ''), (asking = 'cancel'))}>{ORDERS.cancel}</Button>
							{/if}
						</div>
					{:else}
						{#if !moneyCase(data)}<p class="muted">{ORDERS.nothingLeft}</p>{/if}
					{/if}
					{#if moneyCase(data)}
						<div class="actions">
							<Button variant="primary" disabled={!!busy} onclick={askReturn}>{ORDERS.returnMoney}</Button>
							{#if moneyCase(data) === 'claimed'}
								<Button variant="secondary" disabled={!!busy} onclick={() => (asking = 'nothing')}>{ORDERS.nothingCame}</Button>
							{/if}
						</div>
					{/if}
					{#if previous || (canUnpay(data) && claims !== null)}
						<div class="actions">
							{#if previous}
								<Button variant="quiet" disabled={!!busy} onclick={() => askBack('unstep')}>{ORDERS.backStep(backWord)}</Button>
							{/if}
							{#if canUnpay(data) && claims !== null}
								<Button variant="quiet" disabled={!!busy} onclick={() => askBack('unpay')}>{ORDERS.unpay}</Button>
							{/if}
						</div>
					{/if}
				{/if}
				</Write>
			</section>

			<section class="card" aria-labelledby="o-pay">
				<h2 id="o-pay">{ORDERS.payment}</h2>
				<dl>
					<div><dt>{ORDERS.method}</dt><dd>{ORDERS.methods[methodOf(data)]}</dd></div>
					<div><dt>{ORDERS.total}</dt><dd class="strong">{amount(Number(data.total_rial ?? 0))}</dd></div>
				</dl>
				{#if claims === null}
					<p class="muted">{ORDERS.claimsOff}</p>
				{:else if claims.length}
					<h3>{ORDERS.claims}</h3>
					<ul class="plain">
						{#each claims as c (c.id)}
							<li>
								<span>{text(c.data.digits) ? ORDERS.digits(faDigits(text(c.data.digits))) : ORDERS.digitsBlanked}</span>
								<time class="muted" datetime={text(c.data.said_at)}>{jalali(text(c.data.said_at))}</time>
							</li>
						{/each}
					</ul>
				{/if}
			</section>
		</div>

		<div class="column main">
			<section class="card" aria-labelledby="o-lines">
				<h2 id="o-lines">{ORDERS.lines}</h2>
				<ul class="plain lines">
					{#each lines as l, i (i)}
						<li>
							<span class="name">{l.name}</span>
							<span class="muted">{ORDERS.line(faDigits(l.qty), amount(l.price_rial))}</span>
							<span class="amount">{amount(l.total_rial)}</span>
						</li>
					{/each}
				</ul>
				<dl class="sums">
					<div><dt>{ORDERS.itemsTotal}</dt><dd>{amount(Number(data.items_rial ?? 0))}</dd></div>
					<div><dt>{ORDERS.deliveryLine(text(data.delivery_name))}</dt><dd>{amount(Number(data.delivery_rial ?? 0))}</dd></div>
					<div class="strong"><dt>{ORDERS.total}</dt><dd>{amount(Number(data.total_rial ?? 0))}</dd></div>
				</dl>
			</section>

			<section class="card" aria-labelledby="o-buyer">
				<h2 id="o-buyer">{ORDERS.buyer}</h2>
				{#if data.blanked_at}
					<p class="muted">{ORDERS.blanked}</p>
				{:else}
					<dl class="buyer">
						<div><dt>{ORDERS.buyerName}</dt><dd>{text(data.name)}</dd></div>
						<div><dt>{ORDERS.mobile}</dt><dd><Ltr text={faDigits(text(data.mobile))} /></dd></div>
						<div><dt>{ORDERS.place}</dt><dd>{[text(data.province), text(data.city)].filter(Boolean).join(COMMA)}</dd></div>
						<div><dt>{ORDERS.address}</dt><dd class="free">{text(data.address)}</dd></div>
						{#if text(data.tracking_code)}<div><dt>{ORDERS.trackingCode}</dt><dd><Ltr text={text(data.tracking_code)} /></dd></div>{/if}
						{#if text(data.postal_code)}<div><dt>{ORDERS.postalCode}</dt><dd><Ltr text={faDigits(text(data.postal_code))} /></dd></div>{/if}
						{#if text(data.note)}<div><dt>{ORDERS.note}</dt><dd class="free">{text(data.note)}</dd></div>{/if}
					</dl>
				{/if}
			</section>

			<section class="card" aria-labelledby="o-history">
				<h2 id="o-history">{ORDERS.history}</h2>
				{#if revisions === null}<p class="muted">{ORDERS.historyOff}</p>{/if}
				<ol class="plain history">
					{#each moments as m (m.key)}
						<li>
							<span class="what">
								{#if m.by.label}<strong>{m.by.label}</strong>{/if}
								{#if m.by.name}<strong><Ltr text={m.by.name} /></strong>{/if}
								<span>{m.what}</span>
							</span>
							{#if m.detail}<span class="free">{m.detail}</span>{/if}
							<time class="muted" datetime={m.at}>{jalali(m.at)}</time>
						</li>
					{/each}
				</ol>
			</section>
		</div>
	</div>
{/if}

<Dialog
	bind:open={() => asking === 'pay', (v) => (asking = v ? 'pay' : null)}
	title={ORDERS.payTitle}
	description={ORDERS.payText(amount(Number(data.total_rial ?? 0)))}
>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={() => run('shop_order.confirm_payment', {})}>{ORDERS.payYes}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={() => asking === 'send', (v) => !v && (asking = null)} title={ORDERS.sendTitle} description={ORDERS.sendText}>
	<TextField id="o-tracking" label={ORDERS.trackingCode} hint={ORDERS.trackingHint} error={trackingError || undefined} bind:value={tracking} />
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={() => run('shop_order.set_state', { state: 'sent', tracking_code: tracking.trim() })}>{ORDERS.sendYes}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={() => asking === 'delivered', (v) => (asking = v ? 'delivered' : null)} title={ORDERS.deliveredTitle} description={ORDERS.deliveredText}>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={() => run('shop_order.set_state', { state: 'delivered' })}>{ORDERS.deliveredYes}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={() => asking === 'cancel', (v) => (asking = v ? 'cancel' : null)} title={ORDERS.cancelTitle} description={cancelText}>
	<form onsubmit={cancel} novalidate>
		<TextField id="cancel-reason" label={ORDERS.reason} bind:value={reason} error={reasonError || undefined} maxlength={200} required />
	</form>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="danger" loading={!!busy} onclick={() => cancel()}>{ORDERS.cancelYes}</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={() => asking === 'unstep' || asking === 'unpay', (v) => !v && (asking = null)}
	title={asking === 'unpay' ? ORDERS.unpayTitle : ORDERS.backTitle(backWord)}
	description={asking === 'unpay' ? ORDERS.unpayText : ORDERS.backText}
>
	<form onsubmit={goBack} novalidate>
		<TextField id="back-reason" label={ORDERS.backReason} bind:value={reason} error={reasonError || undefined} maxlength={200} required />
	</form>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={() => goBack()}>{ORDERS.backYes}</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={() => asking === 'return', (v) => (asking = v ? 'return' : null)}
	title={ORDERS.returnTitle}
	description={ORDERS.returnText(amount(Number(data.total_rial ?? 0)))}
>
	<DatePicker id="returned-on" label={ORDERS.returnDay} bind:value={day} max={latest} error={dayError || undefined} required />
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={returnMoney}>{ORDERS.returnYes}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={() => asking === 'nothing', (v) => (asking = v ? 'nothing' : null)} title={ORDERS.nothingCameTitle} description={ORDERS.nothingCameText}>
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (asking = null)}>{ORDERS.keep}</Button>
		<Button variant="primary" loading={!!busy} onclick={() => run('shop_order.close_money', { outcome: 'nothing_arrived' })}>{ORDERS.nothingCameYes}</Button>
	{/snippet}
</Dialog>

<style>
	.badges {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
	}
	/* On a phone the next step and the money come first; wide, they stand beside the order. */
	.layout {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-gap-stack);
		align-items: start;
	}
	.column {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	@media (min-width: 64rem) {
		.layout {
			grid-template-columns: minmax(0, 1fr) 22rem;
		}
		.side {
			grid-column: 2;
			grid-row: 1;
		}
		.main {
			grid-column: 1;
			grid-row: 1;
		}
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	h3 {
		margin: var(--space-gap-stack) 0 0.25rem;
		font-size: var(--font-size-md);
	}
	.actions {
		display: grid;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-stack);
	}
	.warn {
		margin: var(--space-gap-stack) 0 0;
		padding: 0.25rem 0.75rem;
		border-inline-start: 4px solid var(--color-state-warning);
	}
	.muted {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	dl {
		margin: 0;
		display: grid;
		gap: 0.35rem;
	}
	dl > div {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: var(--space-gap-inline);
	}
	dt {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		text-align: end;
	}
	.buyer > div {
		display: grid;
		grid-template-columns: 7rem minmax(0, 1fr);
		justify-content: start;
	}
	.buyer dd {
		text-align: start;
	}
	.strong {
		font-weight: 700;
	}
	.free {
		white-space: pre-line;
	}
	.plain {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.plain li {
		display: grid;
		gap: 0.15rem;
		padding-block: 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	.plain li:first-child {
		border-block-start: 0;
	}
	.lines li {
		grid-template-columns: minmax(0, 1fr) auto;
	}
	.lines .name {
		grid-column: 1 / -1;
		font-weight: 600;
	}
	.amount {
		text-align: end;
		white-space: nowrap;
	}
	.lines + .sums {
		padding-block-start: var(--space-gap-stack);
		border-block-start: 2px solid var(--color-border-strong);
	}
	.what {
		display: flex;
		flex-wrap: wrap;
		gap: 0 0.35rem;
		align-items: baseline;
	}
</style>
