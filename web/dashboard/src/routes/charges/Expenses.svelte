<script lang="ts">
	import { Earlier, NotKnown, tellEarlier } from '$lib/once';
	import { Button, DatePicker, Dialog, EmptyState, Select, Skeleton, TextField, toasts } from '$lib/components';
	import { CHARGES } from './messages';
	import { siteToday } from '$lib/siteDay';
	import { day, message, money, rials, run } from './logic';
	import { runOnce } from './once';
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

	/** Null until this building has answered: neither another's amounts nor "none" stand here meanwhile. */
	let list = $state<Expense[] | null>(null);
	let total = $state(0);
	let error = $state('');
	let open = $state(false);
	let category = $state('cleaning');
	let title = $state('');
	let typed = $state('');
	let spentOn = $state<string | null>(null);
	let busy = $state(false);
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

	/** Only the latest question may write: a slow answer for the one before must not stand in its place. */
	let latest = 0;
	/** `quiet`: it is only read again, and what stands stays if that fails. */
	async function load(quiet = false) {
		const mine = ++latest;
		try {
			const got = await run<{ total_rial: number; expenses: Expense[] }>('charges.expense.list', { building });
			if (mine !== latest) return;
			list = got.expenses;
			total = got.total_rial;
		} catch (e) {
			if (mine === latest && !quiet) error = message(e);
		}
	}
	$effect(() => {
		void building;
		list = null;
		void load();
	});

	function add() {
		category = 'cleaning';
		title = typed = error = '';
		// The site's day; a day the person has picked meanwhile stays.
		spentOn = null;
		void siteToday().then((d) => (spentOn ??= d));
		open = true;
	}

	async function save() {
		const amount = rials(typed);
		if (!amount) {
			error = CHARGES.wholeAmount;
			return;
		}
		if (!spentOn) {
			error = CHARGES.errors.date;
			return;
		}
		busy = true;
		error = '';
		try {
			await runOnce('charges.expense.add', building, { building, category, title, amount_rial: amount, spent_on: spentOn }, true);
			open = false;
			toasts.show(CHARGES.amountRecorded(money(amount)), 'success');
			await load();
		} catch (e) {
			if (e instanceof Earlier) {
				open = false;
				tellEarlier(e, `${title} · ${money(amount)}`);
			} else error = message(e);
			if (e instanceof Earlier || e instanceof NotKnown) void load(true);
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

<div class="head">
	<p>{CHARGES.total}: <strong>{list ? money(total) : '…'}</strong></p>
	<Button variant="primary" onclick={add}>{CHARGES.addExpense}</Button>
</div>
{#if list === null}
	{#if !error}<Skeleton lines={3} />{/if}
{:else if list.length === 0}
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
{#if error && !open && !reversing}<p class="error" role="alert">{error}</p>{/if}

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
	.error {
		color: var(--color-state-danger);
	}
</style>
