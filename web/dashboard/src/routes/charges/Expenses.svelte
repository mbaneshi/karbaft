<script lang="ts">
	import { Button, DatePicker, Dialog, EmptyState, ErrorPanel, Select, Skeleton, TextField } from '$lib/components';
	import { CHARGES } from '$lib/messages/charges';
	import { day, message, money, requestId, rials, run } from './logic';
	import MoneyField from './MoneyField.svelte';

	interface Expense {
		id: number;
		category: string;
		title: string;
		amount_rial: number;
		spent_on: string;
		reverses: number | null;
		reversed: boolean;
	}

	let { building }: { building: string } = $props();

	/** Null until the first answer: nothing is called empty before the server says so. */
	let list = $state<Expense[] | null>(null);
	let total = $state(0);
	let failure = $state('');
	let error = $state('');
	let open = $state(false);
	let category = $state('cleaning');
	let title = $state('');
	let typed = $state('');
	let spentOn = $state<string | null>(null);
	let busy = $state(false);
	let once = '';
	let back = $state<Expense | null>(null);
	let reason = $state('');
	let reversing = $state(false);

	const kinds = [
		{ value: 'cleaning', label: CHARGES.cleaning },
		{ value: 'utilities', label: CHARGES.utilities },
		{ value: 'lift', label: CHARGES.lift },
		{ value: 'repair', label: CHARGES.repair },
		{ value: 'insurance', label: CHARGES.insurance },
		{ value: 'other', label: CHARGES.other }
	];
	const kind = (value: string) => kinds.find((k) => k.value === value)?.label ?? value;

	async function load() {
		failure = '';
		try {
			const got = await run<{ total_rial: number; expenses: Expense[] }>('charges.expense.list', { building });
			list = got.expenses;
			total = got.total_rial;
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void building;
		void load();
	});

	function add() {
		category = 'cleaning';
		title = typed = error = '';
		once = requestId();
		spentOn = new Date().toISOString().slice(0, 10);
		open = true;
	}

	async function save() {
		const amount = rials(typed);
		if (!amount) {
			error = CHARGES.wholeAmount;
			return;
		}
		busy = true;
		error = '';
		try {
			await run('charges.expense.add', { building, category, title, amount_rial: amount, spent_on: spentOn, request_id: once });
			open = false;
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}

	async function reverse() {
		busy = true;
		error = '';
		try {
			await run('charges.expense.reverse', { expense: back?.id, reason });
			reversing = false;
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if failure}
	<ErrorPanel message={failure} onretry={load} />
{:else if list === null}
	<Skeleton />
{:else}
	<div class="head">
		<p>{CHARGES.total}: <strong>{money(total)}</strong></p>
		<Button variant="primary" onclick={add}>{CHARGES.addExpense}</Button>
	</div>
	{#if list.length === 0}
		<EmptyState title={CHARGES.noExpenses} icon="empty" />
	{:else}
		<ul>
			{#each list as e (e.id)}
				<li>
					<span><strong>{e.title}</strong> · {kind(e.category)} · {day(e.spent_on)}</span>
					<span>{money(e.amount_rial)}</span>
					{#if e.reversed}
						<em>{CHARGES.reversed}</em>
					{:else if e.reverses === null}
						<Button
							variant="quiet"
							onclick={() => {
								back = e;
								reason = error = '';
								reversing = true;
							}}>{CHARGES.reverse}</Button
						>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
{/if}

<Dialog bind:open title={CHARGES.addExpense}>
	<Select id="expense-kind" label={CHARGES.category} options={kinds} bind:value={category} />
	<TextField id="expense-title" label={CHARGES.expenseTitle} bind:value={title} />
	<MoneyField id="expense-amount" label={CHARGES.amount} bind:value={typed} />
	<DatePicker id="expense-day" label={CHARGES.spentOn} bind:value={spentOn} />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={save}>{CHARGES.save}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={reversing} title={CHARGES.reverseTitle} description={back?.title}>
	<TextField id="expense-reason" label={CHARGES.reason} bind:value={reason} />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (reversing = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={reverse}>{CHARGES.reverse}</Button>
	{/snippet}
</Dialog>

<style>
	.head,
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	ul {
		list-style: none;
		padding: 0;
	}
	li {
		padding-block: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	li span {
		overflow-wrap: anywhere;
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
