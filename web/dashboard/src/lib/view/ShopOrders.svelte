<script lang="ts">
	import { useReadOnly } from '$lib/readOnly';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import type { Row } from '$lib/api/daftar';
	import { Button, EmptyState, ErrorPanel, Select, Skeleton, TextField } from '$lib/components';
	import { DataTable, type TableColumn, type TableQuery } from '$lib/components/data';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { useScreen } from './screenState.svelte';
	import type { EntityRow } from '$lib/types';
	import { listUpTo } from '../../routes/shop/data';
	import DeliveryFirst from '../../routes/shop/DeliveryFirst.svelte';
	import { ORDERS, SHOP } from '../../routes/shop/messages';
	import { refusal } from '../../routes/shop/orderData';
	import { inView, matches, orderRow, STEPS, stateWord, type State, type View } from '../../routes/shop/orders';
	import { refreshWaiting } from '../../routes/shop/waiting.svelte';

	/**
	 * The orders, newest first, and the day's three questions as buttons with
	 * their counts: what is new, whose payment is to be checked, what goes out.
	 * The list API has no filter, so the newest orders are loaded and narrowed
	 * here; nothing about an order is put in the address or kept in the
	 * browser.
	 */
	let { list = listUpTo, waiting = refreshWaiting, shut = $bindable(false) }: { list?: typeof listUpTo; waiting?: typeof refreshWaiting; shut?: boolean } = $props();
	const screen = useScreen();
	let orders = $state<EntityRow[] | null>(null);
	let capped = $state(false);
	let denied = $state<'forbidden' | 'off' | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	let view = $state<View>('');
	/** What is looked for. Kept here only: a name or a number never goes to the address or the server. */
	let typed = $state('');
	let shown: Row[] = [];

	$effect(() => {
		void attempt;
		failure = '';
		list('shop_order').then(
			(list) => {
				orders = list.items;
				capped = list.capped;
				waiting();
			},
			(e) => {
				denied = refusal(e);
				if (!denied) failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			}
		);
	});

	// Refused or unread, the head keeps its title only, by the route's hand or by the document.
	$effect(() => {
		shut = !!(denied || failure);
		screen.off = shut;
	});

	const queues: { view: View; name: string }[] = [
		{ view: '', name: ORDERS.queue.all },
		{ view: 'new', name: ORDERS.queue.new },
		{ view: 'check', name: ORDERS.queue.check },
		{ view: 'send', name: ORDERS.queue.send }
	];
	const count = (v: View) => faDigits((orders ?? []).filter((o) => inView(o.data, v)).length);
	const inList = $derived((orders ?? []).filter((o) => inView(o.data, view) && matches(o.data, typed)));

	const stateValue = $derived(view.startsWith('state:') ? view.slice(6) : 'any');
	const states = [{ value: 'any', label: ORDERS.anyState }, ...([...STEPS, 'cancelled'] as State[]).map((s) => ({ value: s, label: stateWord(s) }))];

	const columns: TableColumn[] = [
		{ key: 'number', label: ORDERS.colNumber, kind: 'text' },
		{ key: 'placed_at', label: ORDERS.colDate, kind: 'datetime' },
		{ key: 'name', label: ORDERS.colBuyer, kind: 'text' },
		{ key: 'total', label: ORDERS.colTotal, kind: 'text' },
		{ key: 'state', label: ORDERS.colState, kind: 'text' },
		{ key: 'payment', label: ORDERS.colPayment, kind: 'text' }
	];

	/** Pages of what is already loaded; the cursor is the next row's place. */
	const load = $derived.by(() => {
		const rows = inList.map(orderRow);
		return async (q: TableQuery) => {
			const from = Number(q.after ?? 0);
			shown = rows.slice(from, from + q.limit);
			return { rows: shown, next: from + q.limit < rows.length ? String(from + q.limit) : null };
		};
	});

	const open = (r: Row) => void goto(`${base}/shop/orders/${encodeURIComponent(r.key)}`);

	// A click on a cell opens its row too (Enter does it from the keyboard).
	function onclick(e: MouseEvent) {
		const t = e.target as HTMLElement;
		if (t.closest('button, a, input, select, textarea, label')) return;
		const cell = t.closest<HTMLElement>('td[data-r]');
		const r = cell ? Number(cell.dataset.r) : 0;
		if (r > 0 && shown[r - 1]) open(shown[r - 1]);
	}

	const readOnly = useReadOnly();
</script>

{#if denied === 'forbidden'}
	<EmptyState title={ORDERS.noAccess} text={ORDERS.noAccessText} icon="user" />
{:else if denied}
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !orders}
	<Skeleton lines={6} />
{:else}
	<DeliveryFirst />
	{#if orders.length === 0}
		<EmptyState title={ORDERS.emptyTitle} text={readOnly() ? undefined : ORDERS.emptyText} icon="empty" />
	{:else}
		<div class="find">
			<TextField id="order-find" label={ORDERS.find} hint={ORDERS.findHint} bind:value={typed} />
		</div>
		<div class="filters">
			<div class="queues" role="group" aria-label={ORDERS.queues}>
				{#each queues as q (q.view)}
					<Button variant={view === q.view ? 'primary' : 'secondary'} aria-pressed={view === q.view} onclick={() => (view = q.view)}>
						{ORDERS.queueCount(q.name, count(q.view))}
					</Button>
				{/each}
			</div>
			<div class="state">
				<Select
					id="order-state"
					label={ORDERS.stateFilter}
					options={states}
					value={stateValue}
					onchange={(v) => (view = v === 'any' ? '' : (`state:${v}` as View))}
				/>
			</div>
		</div>
		{#if capped}<p class="note" role="note">{ORDERS.listCapped(faDigits(orders.length))}</p>{/if}

		{#if inList.length === 0}
			<EmptyState title={ORDERS.noneInView} icon="search">
				{#snippet action()}<Button onclick={() => ((view = ''), (typed = ''))}>{ORDERS.showAll}</Button>{/snippet}
			</EmptyState>
		{:else}
			{#snippet rowAction({ row, name }: { row: Row; name: string })}
				<Button variant="quiet" icon="chevron-end" aria-label={ORDERS.open(name)} title={ORDERS.open(name)} onclick={() => open(row)} />
			{/snippet}
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<div class="table" {onclick}>
				{#key `${view}|${typed}`}
					<DataTable label={ORDERS.orders} {columns} {load} pageSize={25} tools={false} {rowAction} rowActionLabel={ORDERS.colActions} onrowopen={open} />
				{/key}
			</div>
		{/if}
	{/if}
{/if}

<style>
	.find {
		max-inline-size: 24rem;
		margin-block-end: var(--space-gap-stack);
	}
	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	.queues {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--space-gap-inline);
		flex: 1 1 18rem;
	}
	.state {
		flex: 1 1 100%;
		margin-block-end: calc(-1 * var(--space-gap-stack));
	}
	@media (min-width: 40rem) {
		.state {
			flex: 0 1 14rem;
			min-inline-size: 12rem;
		}
		.queues {
			display: flex;
			flex-wrap: wrap;
		}
	}
	.note {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.table :global(td[data-r]) {
		cursor: pointer;
	}
</style>
