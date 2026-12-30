<script lang="ts">
	import { Button, DatePicker, Dialog, EmptyState, Link, NumberField, Select, TextField } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { createEntity, updateEntity } from '$lib/api/entities';
	import { base } from '$app/paths';
	import { CHARGES } from './messages';
	import type { EntityRow } from '$lib/types';
	import { listUpTo } from '../shop/data';
	import { siteToday } from '$lib/siteDay';
	import { day, message, money, rials } from './logic';
	import MoneyField from './MoneyField.svelte';

	/** The building's leases, in toman, with their own form. */
	let { units, ending }: { units: EntityRow[]; ending: { lease: string }[] } = $props();

	let leases = $state<EntityRow[]>([]);
	let tenants = $state<EntityRow[]>([]);
	let failure = $state('');
	let open = $state(false);
	let editing = $state<EntityRow | null>(null);
	let unit = $state('');
	let tenant = $state('');
	let name = $state('');
	let phone = $state('');
	let rent = $state('');
	let deposit = $state('');
	let payDay = $state<number | null>(null);
	let from = $state<string | null>(null);
	let until = $state<string | null>(null);
	let error = $state('');
	let busy = $state(false);

	async function load() {
		try {
			const [l, t] = await Promise.all([listUpTo('charges_lease'), listUpTo('charges_tenant')]);
			leases = l.items;
			tenants = t.items;
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void load();
	});

	const unitLabel = (id: unknown) => faDigits(String(units.find((u) => u.id === id)?.data.label ?? ''));
	const tenantName = (id: unknown) => String(tenants.find((t) => t.id === id)?.data.name ?? '');
	const shown = $derived(leases.filter((l) => units.some((u) => u.id === l.data.unit)));
	const soon = $derived(new Set(ending.map((e) => e.lease)));

	function edit(row: EntityRow | null) {
		editing = row;
		const d = row?.data ?? {};
		unit = String(d.unit ?? units[0]?.id ?? '');
		tenant = String(d.tenant ?? '');
		name = phone = error = '';
		rent = d.rent_rial ? String(Number(d.rent_rial) / 10) : '';
		deposit = d.deposit_rial ? String(Number(d.deposit_rial) / 10) : '';
		payDay = d.pay_day ? Number(d.pay_day) : null;
		// A new lease starts on the site's day; a day the person has picked meanwhile stays.
		from = d.from ? String(d.from) : null;
		if (!d.from) void siteToday().then((today) => (from ??= today));
		until = d.until ? String(d.until) : null;
		open = true;
	}

	async function save() {
		const rentRial = rials(rent);
		const depositRial = deposit.trim() === '' ? 0 : rials(deposit);
		if (rentRial === null || depositRial === null) {
			error = CHARGES.wholeAmount;
			return;
		}
		if (!tenant && name.trim() === '') {
			error = CHARGES.errors.name;
			return;
		}
		busy = true;
		from ??= await siteToday();
		busy = false;
		if (!open) return;
		if (!from) {
			error = CHARGES.errors.date;
			return;
		}
		busy = true;
		error = '';
		try {
			let who = tenant;
			if (!who) {
				who = (await createEntity('charges_tenant', { name: name.trim(), phone: phone.trim() || null })).id;
				// A second press after a refused lease uses the tenant already made.
				tenant = who;
				tenants = [...tenants, { id: who, version: 1, data: { name: name.trim() }, updated_at: '' }];
			}
			const data = {
				...(editing?.data ?? {}),
				unit,
				tenant: who,
				from,
				until,
				rent_rial: rentRial,
				deposit_rial: depositRial,
				pay_day: payDay ?? 0
			};
			if (editing) await updateEntity('charges_lease', editing.id, data, editing.version);
			else await createEntity('charges_lease', data);
			open = false;
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="head">
	<Link href={`${base}/charges/setup`}>{CHARGES.setup}</Link>
	<Button variant="primary" disabled={units.length === 0} onclick={() => edit(null)}>{CHARGES.newLease}</Button>
</div>
{#if failure}<p class="error" role="alert">{failure}</p>{/if}
{#if shown.length === 0}
	<EmptyState title={CHARGES.noLeases} icon="calendar" />
{:else}
	<ul>
		{#each shown as l (l.id)}
			<li>
				<span>
					<strong>{CHARGES.unit(unitLabel(l.data.unit))}</strong> · {tenantName(l.data.tenant)} · {money(Number(l.data.rent_rial))}
					{#if l.data.until}<small>{CHARGES.endsOn(day(String(l.data.until)))}</small>{/if}
					{#if soon.has(l.id)}<em>{CHARGES.endingSoon}</em>{/if}
				</span>
				<Button variant="quiet" onclick={() => edit(l)}>{CHARGES.edit}</Button>
			</li>
		{/each}
	</ul>
{/if}

<Dialog bind:open title={editing ? CHARGES.leaseTitle : CHARGES.newLease}>
	<Select id="lease-unit" label={CHARGES.unitWord} options={units.map((u) => ({ value: u.id, label: unitLabel(u.id) }))} bind:value={unit} />
	<Select
		id="lease-tenant"
		label={CHARGES.tenant}
		options={[{ value: '', label: CHARGES.newTenant }, ...tenants.map((t) => ({ value: t.id, label: String(t.data.name) }))]}
		bind:value={tenant}
	/>
	{#if !tenant}
		<TextField id="lease-name" label={CHARGES.name} bind:value={name} />
		<TextField id="lease-mobile" label={CHARGES.mobile} type="tel" bind:value={phone} dir="ltr" />
	{/if}
	<MoneyField id="lease-rent" label={CHARGES.rentMonthly} bind:value={rent} />
	<MoneyField id="lease-deposit" label={CHARGES.deposit} bind:value={deposit} />
	<NumberField id="lease-pay-day" label={CHARGES.payDay} bind:value={payDay} min={1} max={31} />
	<DatePicker id="lease-from" label={CHARGES.start} bind:value={from} />
	<DatePicker id="lease-until" label={CHARGES.end} bind:value={until} />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={save}>{CHARGES.save}</Button>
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
	small {
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
