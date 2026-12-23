<script lang="ts">
	import { Button, DatePicker, Dialog, Select, TextField } from '$lib/components';
	import { CHARGES } from '$lib/messages/charges';
	import { message, requestId, rials, run } from './logic';

	/** «پرداخت شد»: what the owner saw arrive. Sent twice with one id, it is recorded once. */
	let {
		target = $bindable(null),
		done
	}: {
		target?: { lease: string; unit: string; owed_rial: number } | null;
		done: () => void;
	} = $props();

	let open = $state(false);
	let typed = $state('');
	let paidOn = $state<string | null>(null);
	let method = $state('card');
	let tracking = $state('');
	let error = $state('');
	let busy = $state(false);
	let id = '';

	$effect(() => {
		if (!target) return;
		open = true;
		typed = String(Math.max(0, Math.trunc(target.owed_rial / 10)) || '');
		paidOn = new Date().toISOString().slice(0, 10);
		method = 'card';
		tracking = error = '';
		id = requestId();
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

	async function save() {
		const amount = rials(typed);
		if (!amount) {
			error = CHARGES.wholeAmount;
			return;
		}
		busy = true;
		error = '';
		try {
			await run('charges.payment.record', {
				lease: target?.lease,
				amount_rial: amount,
				paid_on: paidOn,
				method,
				tracking,
				request_id: id
			});
			open = false;
			done();
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={CHARGES.payTitle(target?.unit ?? '')}>
	<TextField id="pay-amount" label={CHARGES.amount} bind:value={typed} inputmode="numeric" dir="ltr" />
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
