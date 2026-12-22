<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { recordPayment } from '$lib/api/crm';
	import { Button, DatePicker, Dialog, TextField } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { paymentOf, tomanEcho } from './logic';
	import { faDigits } from '$lib/components/digits';
	import { CRM } from './messages';
	import { refusalMessage } from './queue/logic';

	/**
	 * «ثبت پرداخت»: `crm.payment.record`. The amount collected (typed in toman,
	 * stored in rials), its day and its proof are all required; an open deal
	 * moves to payment received. A refusal shows its copy and leaves the page
	 * as it was (no `ondone`).
	 */
	let {
		open = $bindable(false),
		opportunity,
		ondone
	}: { open?: boolean; opportunity: { id: string; title: string }; ondone: () => void } = $props();

	let amount = $state('');
	let day = $state<string | null>(null);
	let reference = $state('');
	let busy = $state(false);
	let failure = $state('');

	// Each opening starts clean: Cancel, Escape or a close after a refusal
	// leaves nothing typed or shown for the next time.
	$effect.pre(() => {
		if (!open) {
			amount = '';
			day = null;
			reference = '';
			failure = '';
		}
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		// Enter while a save is in flight: one call only.
		if (busy) return;
		failure = '';
		const evidence = paymentOf(amount, day, reference);
		if (typeof evidence === 'string') {
			failure = CRM.paymentIncomplete;
			return;
		}
		busy = true;
		try {
			const res = await recordPayment(opportunity.id, evidence);
			if ('refused' in res) {
				failure = refusalMessage(res.refused);
				return;
			}
			amount = '';
			day = null;
			reference = '';
			open = false;
			ondone();
		} catch (err) {
			failure = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={CRM.closeDealTitle(opportunity.title)}>
	<form id="crm-close" class="form" onsubmit={save}>
		<TextField id="crm-close-amount" label={CRM.closeDealAmount} hint={tomanEcho(amount) ? CRM.paymentEcho(faDigits(tomanEcho(amount))) : undefined} bind:value={amount} inputmode="numeric" dir="ltr" required />
		<DatePicker id="crm-close-day" label={CRM.paymentDay} bind:value={day} />
		<TextField id="crm-close-ref" label={CRM.paymentReference} hint={CRM.paymentReferenceHint} bind:value={reference} maxlength={120} dir="ltr" required />
		<p class="confirm">{CRM.closeDealConfirm}</p>
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-close" variant="primary" loading={busy}>{CRM.closeDealSubmit}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.confirm {
		margin: 0;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
