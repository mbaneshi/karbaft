<script lang="ts">
	import { Earlier, NotKnown, tellEarlier } from '$lib/once';
	import { Button, DatePicker, Dialog, Select, TextField, ToggleGroup, toasts } from '$lib/components';
	import { CHARGES } from './messages';
	import { siteToday } from '$lib/siteDay';
	import { message, money, rials, run } from './logic';
	import { runOnce } from './once';
	import MoneyField from './MoneyField.svelte';

	/** «پرداخت شد»: what the owner saw arrive. Sent twice for one lease with no answer between, it is recorded once. */
	let {
		target = $bindable(null),
		done,
		reread
	}: {
		target?: { lease: string; unit: string; owed_rial: number } | null;
		done: () => void;
		/** Not known whether it was written: the rows are read again, and nothing on the screen goes if that fails. */
		reread: () => void;
	} = $props();

	let open = $state(false);
	let typed = $state('');
	let how = $state('full');
	let paidOn = $state<string | null>(null);
	let method = $state('card');
	let tracking = $state('');
	let error = $state('');
	let busy = $state(false);

	$effect(() => {
		if (!target) return;
		open = true;
		typed = String(Math.max(0, Math.trunc(target.owed_rial / 10)) || '');
		// The site's day; a day the person has picked meanwhile stays.
		paidOn = null;
		void siteToday().then((d) => (paidOn ??= d));
		method = 'card';
		how = 'full';
		tracking = error = '';
	});
	$effect(() => {
		if (!open) target = null;
	});

	const methods = [
		{ value: 'card', label: CHARGES.card },
		{ value: 'cash', label: CHARGES.cash },
		{ value: 'transfer', label: CHARGES.transfer },
		{ value: 'cheque', label: CHARGES.cheque }
	];

	const hows = [
		{ value: 'full', label: CHARGES.full },
		{ value: 'part', label: CHARGES.part }
	];
	function choose(v: string | string[]) {
		typed = v === 'part' ? '' : String(Math.max(0, Math.trunc((target?.owed_rial ?? 0) / 10)) || '');
	}

	/** A wrong tap is put right by a reversal line, never by removing one. */
	async function undo(line: number) {
		try {
			await run('charges.line.reverse', { line, reason: CHARGES.undoReason });
			toasts.show(CHARGES.undone, 'success');
			done();
		} catch (e) {
			toasts.show(message(e), 'danger', 0);
		}
	}

	async function save() {
		const amount = rials(typed);
		if (!amount) {
			error = CHARGES.wholeAmount;
			return;
		}
		if (!paidOn) {
			error = CHARGES.errors.date;
			return;
		}
		busy = true;
		error = '';
		try {
			const made = await runOnce<{ line: number; again?: boolean }>('charges.payment.record', target!.lease, {
				lease: target!.lease,
				amount_rial: amount,
				paid_on: paidOn,
				method,
				tracking
			});
			open = false;
			toasts.show(CHARGES.recorded(money(amount)), 'success', 10_000, {
				label: CHARGES.undo,
				run: () => void undo(made.line)
			});
			done();
		} catch (e) {
			if (e instanceof Earlier) {
				tellEarlier(e, CHARGES.unit(target?.unit ?? ''));
				open = false;
			} else error = message(e);
			if (e instanceof Earlier || e instanceof NotKnown) reread();
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={CHARGES.payTitle(target?.unit ?? '')}>
	<ToggleGroup label={CHARGES.howMuch} items={hows} bind:value={how} onchange={choose} />
	<MoneyField id="pay-amount" label={CHARGES.amount} bind:value={typed} />
	<DatePicker id="pay-day" label={CHARGES.paidOn} bind:value={paidOn} />
	<Select id="pay-method" label={CHARGES.method} options={methods} bind:value={method} />
	<TextField id="pay-tracking" label={CHARGES.tracking} bind:value={tracking} dir="ltr" />
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CHARGES.cancel}</Button>
		<Button variant="primary" loading={busy} onclick={save}>{CHARGES.save}</Button>
	{/snippet}
</Dialog>

<style>
	.error {
		color: var(--color-state-danger);
	}
</style>
