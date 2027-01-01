<script lang="ts">
	import { Earlier, NotKnown, tellEarlier } from '$lib/once';
	import { page } from '$app/state';
	import { base } from '$app/paths';
	import { Button, Dialog, EmptyState, ErrorPanel, Link, PageHeader, Select, Skeleton, TextField, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { getEntity } from '$lib/api/entities';
	import { siteToday } from '$lib/siteDay';
	import { CHARGES } from '../../messages';
	import { listUpTo } from '../../../shop/data';
	import { day, message, money, monthLabel, monthOptions, rials, run, thisMonth } from '../../logic';
	import { runOnce } from '../../once';
	import MoneyField from '../../MoneyField.svelte';

	interface Line {
		id: number;
		lease: string;
		month: string;
		amount_rial: number;
		title: string;
		paid_on: string;
		tracking: string;
		reverses: number | null;
		reversed: boolean;
	}

	/** One unit's account: every line, its balance, and how a mistake is put right. */
	const unit = $derived(page.params.id ?? '');
	let label = $state('');
	let leases = $state<{ value: string; label: string }[]>([]);
	let lines = $state<Line[] | null>(null);
	let balance = $state(0);
	let failure = $state('');
	let attempt = $state(0);
	let error = $state('');
	let busy = $state(false);
	let back = $state<Line | null>(null);
	let reversing = $state(false);
	let reason = $state('');
	let adding = $state(false);
	let lease = $state('');
	let title = $state('');
	let typed = $state('');
	let month = $state('');
	/** The site's month cannot be read, so the person says which one. */
	let askMonth = $state(false);

	/** Only the latest question may write: a slow answer for the one before must not stand in its place. */
	let latest = 0;
	/** `quiet`: it is only read again, and what stands stays if that fails. */
	async function load(quiet = false) {
		const mine = ++latest;
		failure = '';
		try {
			const [row, got, all] = await Promise.all([
				getEntity('charges_unit', unit),
				run<{ balance_rial: number; lines: Line[] }>('charges.unit.account', { unit }),
				listUpTo('charges_lease')
			]);
			if (mine !== latest) return;
			label = String(row.data.label ?? '');
			lines = got.lines;
			balance = got.balance_rial;
			leases = all.items
				.filter((l) => l.data.unit === unit)
				.map((l) => ({
					value: l.id,
					label: `${CHARGES.lease} ${all.refTitles[String(l.data.tenant)] ?? ''} · ${day(String(l.data.from))}`
				}));
		} catch (e) {
			if (mine === latest && !quiet) failure = message(e);
		}
	}
	$effect(() => {
		void unit;
		void attempt;
		void load();
	});

	async function act(write: () => Promise<unknown>, close: () => void, said = '', what = '') {
		busy = true;
		error = '';
		try {
			await write();
			close();
			if (said) toasts.show(said, 'success');
			await load();
		} catch (e) {
			if (e instanceof Earlier) {
				close();
				tellEarlier(e, `${CHARGES.unit(faDigits(label))} · ${what}`);
			} else error = message(e);
			if (e instanceof Earlier || e instanceof NotKnown) void load(true);
		} finally {
			busy = false;
		}
	}

	function add() {
		lease = leases[0]?.value ?? '';
		title = typed = error = '';
		month = '';
		askMonth = false;
		void siteToday().then((d) => (d ? (month = thisMonth(new Date(`${d}T12:00`))) : (askMonth = true)));
		adding = true;
	}
	function save() {
		const amount = rials(typed);
		if (!amount) {
			error = CHARGES.wholeAmount;
			return;
		}
		if (!month) {
			error = CHARGES.errors.date;
			return;
		}
		void act(() => runOnce('charges.charge.add', lease, { lease, month, amount_rial: amount, title }, true), () => (adding = false), CHARGES.amountRecorded(money(amount)), `${title} · ${money(amount)}`);
	}
</script>

<PageHeader title={CHARGES.unit(faDigits(label))}>
	{#snippet actions()}
		{#if leases.length > 0}<Button onclick={add}>{CHARGES.addCharge}</Button>{/if}
	{/snippet}
</PageHeader>
<p><Link href={`${base}/charges`}>{CHARGES.title}</Link></p>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if lines === null}
	<Skeleton />
{:else}
	<p>{CHARGES.balance}: <strong>{money(balance)}</strong></p>
	<h2>{CHARGES.lines}</h2>
	{#if lines.length === 0}
		<EmptyState title={CHARGES.noLines} icon="empty" />
	{:else}
		<ul>
			{#each lines as l (l.id)}
				<li>
					<span>
						<strong>{l.title}</strong> · {monthLabel(l.month)}
						{#if l.paid_on}· {day(l.paid_on)}{/if}
						{#if l.tracking}· <bdi dir="ltr">{l.tracking}</bdi>{/if}
					</span>
					<span>{money(l.amount_rial)}</span>
					{#if l.reversed}
						<em>{CHARGES.reversed}</em>
					{:else if l.reverses === null}
						<Button
							variant="quiet"
							onclick={() => {
								back = l;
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

<Dialog bind:open={reversing} title={CHARGES.reverseTitle} description={back ? `${back.title} · ${money(back.amount_rial)}` : ''}>
	<TextField id="line-reason" label={CHARGES.reason} bind:value={reason} />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (reversing = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={() => act(() => run('charges.line.reverse', { line: back?.id, reason }), () => (reversing = false))}>{CHARGES.reverse}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={adding} title={CHARGES.addCharge}>
	<Select id="charge-lease" label={CHARGES.lease} options={leases} bind:value={lease} />
	{#if askMonth}<Select id="charge-month" label={CHARGES.month} options={monthOptions()} bind:value={month} />{/if}
	<TextField id="charge-title" label={CHARGES.chargeTitle} bind:value={title} />
	<MoneyField id="charge-amount" label={CHARGES.amount} bind:value={typed} />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (adding = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={save}>{CHARGES.save}</Button>
	{/snippet}
</Dialog>

<style>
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
	.error {
		color: var(--color-state-danger);
	}
</style>
