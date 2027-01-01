<script lang="ts">
	import { base } from '$app/paths';
	import { Button, Dialog, EmptyState, ErrorPanel, Link, PageHeader, Select, Skeleton, Tabs } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { CHARGES } from './messages';
	import { GUIDE_LINK } from './guideLink';
	import type { EntityRow } from '$lib/types';
	import { listUpTo } from '../shop/data';
	import Expenses from './Expenses.svelte';
	import { day, message, money, monthOptions, run, thisMonth, type MonthView, type Owing } from './logic';
	import Leases from './Leases.svelte';
	import MonthDialog from './MonthDialog.svelte';
	import PayDialog from './PayDialog.svelte';

	let { shows }: { shows: 'month' | 'expenses' | 'leases' } = $props();

	/** The month on a phone: expected, received, who still owes, and what to do about it. */
	let buildings = $state<EntityRow[] | null>(null);
	let units = $state<EntityRow[]>([]);
	let building = $state('');
	let month = $state(thisMonth());
	let view = $state<MonthView | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	// svelte-ignore state_referenced_locally
	let tab = $state<string>(shows);
	let paying = $state<{ lease: string; unit: string; owed_rial: number } | null>(null);
	let posting = $state(false);
	let reminding = $state(false);
	let who = $state<Owing | null>(null);
	let note = $state('');
	let busy = $state(false);
	let ending = $state<{ lease: string; unit_label: string; tenant_name: string; until: string }[]>([]);
	let seq = 0;

	const months = monthOptions();
	const tabs = [
		{ value: 'month', label: CHARGES.monthTab },
		{ value: 'expenses', label: CHARGES.expensesTab },
		{ value: 'leases', label: CHARGES.allLeases }
	];

	async function start() {
		failure = '';
		try {
			const [b, u] = await Promise.all([listUpTo('charges_building'), listUpTo('charges_unit')]);
			units = u.items;
			buildings = b.items;
			building ||= b.items[0]?.id ?? '';
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void attempt;
		void start();
	});

	/** `quiet`: it is only read again, and what stands stays if that fails. */
	async function load(quiet = false) {
		if (!building) return;
		const mine = ++seq;
		try {
			const [got, soon] = await Promise.all([
				run<MonthView>('charges.month.view', { building, month }),
				run<{ leases: typeof ending }>('charges.leases.ending', {})
			]);
			if (mine !== seq) return;
			view = got;
			ending = soon.leases;
		} catch (e) {
			if (mine === seq && !quiet) failure = message(e);
		}
	}
	$effect(() => {
		void building;
		void month;
		// "Try again" reads the month again too.
		void attempt;
		// Another building or month: no amount of the one before stands under it meanwhile.
		view = null;
		void load();
	});

	function remind(o: Owing) {
		who = o;
		note = '';
		reminding = true;
	}
	async function send() {
		busy = true;
		try {
			await run('charges.reminder.send', { lease: who?.lease });
			note = CHARGES.sent;
			await load();
		} catch (e) {
			note = message(e);
		} finally {
			busy = false;
		}
	}

	const mine = $derived(units.filter((u) => u.data.building === building));
</script>

<PageHeader title={CHARGES.title}>
	{#snippet actions()}
		{#if view && !view.posted}
			<Button variant="primary" onclick={() => (posting = true)}>{CHARGES.newMonth}</Button>
		{/if}
	{/snippet}
</PageHeader>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if buildings === null}
	<Skeleton />
{:else if buildings.length === 0}
	<p><Link href={`${base}/guide/rent`}>{GUIDE_LINK.firstMonth}</Link></p>
	<EmptyState title={CHARGES.noBuilding} text={CHARGES.noBuildingText} icon="empty">
		{#snippet action()}<Link href={`${base}/e/charges_building/new`}>{CHARGES.addBuilding}</Link>{/snippet}
	</EmptyState>
{:else}
	<p><Link href={`${base}/guide/rent`}>{GUIDE_LINK.firstMonth}</Link></p>
	<div class="filters">
		{#if buildings.length > 1}
			<Select id="charges-building" label={CHARGES.building} bind:value={building} options={buildings.map((b) => ({ value: b.id, label: String(b.data.title ?? b.id) }))} />
		{/if}
		<Select id="charges-month" label={CHARGES.month} bind:value={month} options={months} />
	</div>
	<Tabs items={tabs} bind:value={tab} label={CHARGES.tabs}>
		{#snippet panel(which)}
			{#if which === 'expenses'}
				<Expenses {building} />
			{:else if which === 'leases'}
				<Leases units={mine} {ending} />
			{:else if view}
				<dl>
					<div><dt>{CHARGES.expected}</dt><dd>{money(view.expected_rial)}</dd></div>
					<div><dt>{CHARGES.received}</dt><dd>{money(view.received_rial)}</dd></div>
					<div><dt>{CHARGES.owed}</dt><dd>{money(view.owed_rial)}</dd></div>
				</dl>
				{#if view.posted}<p>{CHARGES.posted}</p>{/if}
				<h2>{CHARGES.whoOwes}</h2>
				{#if view.owing.length === 0}
					<p>{CHARGES.nobodyOwes}</p>
				{:else}
					<ul>
						{#each view.owing as o (o.lease)}
							<li>
								<span>
									<strong>{CHARGES.unit(faDigits(o.unit_label))}</strong> · {o.tenant_name} · {money(o.owed_rial)}
									{#if o.reminded_at}<small>{CHARGES.reminded(day(o.reminded_at))}</small>{/if}
								</span>
								<span class="row">
									{#if o.has_phone}
										<Button onclick={() => remind(o)}>{CHARGES.remind}</Button>
									{:else}
										<small>{CHARGES.noPhone}</small>
									{/if}
									<Button variant="primary" onclick={() => (paying = { lease: o.lease, unit: faDigits(o.unit_label), owed_rial: o.owed_rial })}>{CHARGES.paid}</Button>
								</span>
							</li>
						{/each}
					</ul>
				{/if}
				<h2>{CHARGES.account}</h2>
				<ul class="units">
					{#each mine as u (u.id)}
						<li><Link href={`${base}/charges/unit/${u.id}`}>{CHARGES.unit(faDigits(String(u.data.label)))}</Link></li>
					{/each}
				</ul>
			{:else}
				<Skeleton />
			{/if}
		{/snippet}
	</Tabs>
	<PayDialog bind:target={paying} done={() => void load()} reread={() => void load(true)} />
	<MonthDialog bind:open={posting} {building} {month} done={() => void load()} reread={() => void load(true)} />
	<Dialog bind:open={reminding} title={CHARGES.remindTitle(faDigits(who?.unit_label ?? ''))} description={CHARGES.remindText(money(who?.owed_rial ?? 0))}>
		{#if note}<p role="status">{note}</p>{/if}
		{#snippet actions()}
			<Button onclick={() => (reminding = false)}>{CHARGES.close}</Button>
			<Button variant="primary" loading={busy} disabled={note !== ''} onclick={send}>{CHARGES.send}</Button>
		{/snippet}
	</Dialog>
{/if}

<style>
	.filters,
	.row,
	.units {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	dl {
		margin-block: var(--space-gap-inline);
	}
	/* One line a sum: its name at the start, the amount at the end. */
	dl div {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: var(--space-gap-inline);
		padding-block: 0.25rem;
	}
	dt,
	small {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		font-weight: 700;
	}
	h2 {
		margin-block: var(--space-gap-inline);
	}
	ul {
		list-style: none;
		padding: 0;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	.units li {
		border: 0;
	}
</style>
