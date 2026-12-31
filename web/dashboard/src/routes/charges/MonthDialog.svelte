<script lang="ts">
	import { Earlier, NotKnown, tellEarlier } from '$lib/once';
	import { Button, Dialog, Select } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { CHARGES } from './messages';
	import { message, money, monthLabel, rials, run } from './logic';
	import { runOnce } from './once';
	import MoneyField from './MoneyField.svelte';

	interface Item {
		unit: string;
		unit_label: string;
		lease: string | null;
		rent_rial: number;
		share_rial: number;
	}
	interface Preview {
		items: Item[];
		billed_rial: number;
		owner_rial: number;
		posted: boolean;
	}

	/** «ماه تازه»: what each unit would be charged, then posted once. */
	let {
		open = $bindable(false),
		building,
		month,
		done,
		reread
	}: {
		open?: boolean;
		building: string;
		month: string;
		done: () => void;
		/** As for a payment: the rows again when it is not known whether they were written. */
		reread: () => void;
	} = $props();

	let how = $state('total');
	let total = $state('');
	let each = $state<Record<string, string>>({});
	let preview = $state<Preview | null>(null);
	let error = $state('');
	let busy = $state(false);

	const hows = [
		{ value: 'total', label: CHARGES.sharedTotal },
		{ value: 'each', label: CHARGES.sharedEach }
	];

	function shared() {
		if (how === 'total') {
			const amount = total.trim() === '' ? 0 : rials(total);
			return amount === null ? null : { shared_total_rial: amount };
		}
		const per_unit_rial: Record<string, number> = {};
		for (const [unit, typed] of Object.entries(each)) {
			if (typed.trim() === '') continue;
			const amount = rials(typed);
			if (amount === null) return null;
			per_unit_rial[unit] = amount;
		}
		return { per_unit_rial };
	}

	async function look() {
		const share = shared();
		if (!share) {
			error = CHARGES.wholeAmount;
			return;
		}
		busy = true;
		error = '';
		try {
			preview = await run<Preview>('charges.month.preview', { building, month, ...share });
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}

	$effect(() => {
		if (!open) return;
		total = error = '';
		each = {};
		how = 'total';
		preview = null;
		void look();
	});

	async function post() {
		const share = shared();
		if (!share) {
			error = CHARGES.wholeAmount;
			return;
		}
		busy = true;
		error = '';
		try {
			await runOnce('charges.month.post', `${building}:${month}`, { building, month, ...share });
			open = false;
			done();
		} catch (e) {
			if (e instanceof Earlier) {
				open = false;
				tellEarlier(e, monthLabel(month));
			} else error = message(e);
			if (e instanceof Earlier || e instanceof NotKnown) reread();
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={`${CHARGES.newMonth} · ${monthLabel(month)}`}>
	<Select id="month-how" label={CHARGES.sharedHow} options={hows} bind:value={how} />
	{#if how === 'total'}
		<MoneyField id="month-total" label={CHARGES.sharedAmount} bind:value={total} />
	{/if}
	{#if preview}
		<ul class="items">
			{#each preview.items as item (item.unit)}
				<li>
					<strong>{CHARGES.unit(faDigits(item.unit_label))}</strong>
					{#if item.lease}
						<span>{CHARGES.rent}: {money(item.rent_rial)}</span>
					{:else}
						<span>{CHARGES.emptyUnit}</span>
					{/if}
					<span>{CHARGES.share}: {money(item.share_rial)}</span>
					{#if how === 'each'}
						<MoneyField id={`month-unit-${item.unit}`} label={CHARGES.share} bind:value={each[item.unit]} />
					{/if}
				</li>
			{/each}
		</ul>
		<p>{CHARGES.billed}: <strong>{money(preview.billed_rial)}</strong> · {CHARGES.ownerShare}: {money(preview.owner_rial)}</p>
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CHARGES.cancel}</Button>
		<Button loading={busy} onclick={look}>{CHARGES.preview}</Button>
		<Button variant="primary" loading={busy} disabled={!preview || preview.posted} onclick={post}>{CHARGES.post}</Button>
	{/snippet}
</Dialog>

<style>
	.items {
		list-style: none;
		padding: 0;
		margin: var(--space-gap-stack) 0;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		padding-block: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
