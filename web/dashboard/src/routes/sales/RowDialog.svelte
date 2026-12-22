<script lang="ts">
	import { untrack } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { updateEntity } from '$lib/api/entities';
	import { recordPayment, voidPayment } from '$lib/api/crm';
	import { Button, DatePicker, Dialog, NumberField, Select, TextField } from '$lib/components';
	import type { Option } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '$lib/messages/sales';
	import { applyEdit, editOf, editValid, type Deal } from './logic';
	import { CUSTOMER, paymentOf, tomanEcho, type Stage } from '../crm/logic';
	import { CRM } from '../crm/messages';
	import { refusalMessage } from '../crm/queue/logic';
	import { faDigits } from '$lib/components/digits';
	import { jalaliDay } from '$lib/jalali';

	/**
	 * Change a deal's stage and next follow-up from its row: one update of the
	 * opportunity through its own command, so the history has the step. A lost
	 * deal needs its reason. At a customer stage the dialog also takes the
	 * payment evidence; without it the deal shows as not verified.
	 */
	let {
		open = $bindable(false),
		deal,
		stages,
		ownerFields = false,
		sources = [],
		tz,
		ondone
	}: {
		open?: boolean;
		deal: Deal;
		stages: Option[];
		/** Whether this site's deals have an owner and a next action to edit. */
		ownerFields?: boolean;
		/** The acquisition sources to choose from; empty on a site without the field. */
		sources?: Option[];
		tz: string;
		ondone: (title: string) => void;
	} = $props();

	// The dialog is keyed by the deal and its version, so the first values are the right ones.
	const start = untrack(() => editOf(deal, tz));
	let stage = $state<string>(start.stage);
	let day = $state<string | null>(start.day);
	let lostReason = $state(start.lostReason);
	let owner = $state(start.owner);
	let nextAction = $state(start.nextAction);
	let source = $state(start.source);
	let amount = $state<number | null>(null);
	let paidOn = $state<string | null>(null);
	let reference = $state('');
	let voidReason = $state('');
	let busy = $state(false);
	let failure = $state('');

	const edit = $derived({ stage: stage as Stage, day, lostReason, owner, nextAction, source });
	const name = $derived(deal.business || deal.title);
	const takesPayment = $derived(deal.payments !== null && CUSTOMER.includes(stage as Stage));
	// Typed in toman; `tomanToRial`, inside `paymentOf`, is the only conversion.
	const typed = $derived(amount === null ? '' : String(amount));
	const evidence = $derived(takesPayment ? paymentOf(typed, paidOn, reference) : 'empty');
	const echo = $derived(tomanEcho(typed));
	const toman = (rial: number) => faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, '٬'));

	const message = (err: unknown) => (err instanceof Problem ? problemMessage(err) : NETWORK_ERROR);

	async function voidOne(id: number) {
		busy = true;
		failure = '';
		try {
			const res = await voidPayment(id, voidReason);
			if ('refused' in res) {
				failure = refusalMessage(res.refused);
				return;
			}
			open = false;
			ondone(name);
		} catch (err) {
			failure = message(err);
		} finally {
			busy = false;
		}
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!editValid(edit) || busy) return;
		if (evidence === 'partial') {
			failure = CRM.paymentIncomplete;
			return;
		}
		const data = applyEdit(deal, edit, tz);
		if (!data && evidence === 'empty') {
			open = false;
			return;
		}
		busy = true;
		failure = '';
		try {
			// The edit first: a payment on a deal already at a customer stage moves nothing.
			if (data) await updateEntity('crm_opportunity', deal.id, data, deal.row.version);
			if (evidence !== 'empty') {
				const res = await recordPayment(deal.id, evidence);
				if ('refused' in res) {
					failure = refusalMessage(res.refused);
					return;
				}
			}
			open = false;
			ondone(name);
		} catch (err) {
			failure = message(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={SALES.editFor(name)}>
	<form id="sales-row" class="form" onsubmit={save}>
		<Select id="sales-row-stage" label={SALES.stage} options={stages} bind:value={stage} />
		{#if stage === 'lost'}
			<TextField id="sales-row-lost" label={SALES.lostReason} bind:value={lostReason} required maxlength={500} />
		{/if}
		{#if ownerFields}
			<TextField id="sales-row-owner" label={SALES.owner} hint={SALES.ownerHint} bind:value={owner} maxlength={64} dir="ltr" />
			<TextField id="sales-row-next" label={SALES.nextAction} hint={SALES.nextActionHint} bind:value={nextAction} maxlength={300} />
		{/if}
		{#if sources.length}
			<Select id="sales-row-source" label={SALES.source} options={sources} bind:value={source} />
		{/if}
		<DatePicker id="sales-row-day" label={SALES.followUpDay} hint={SALES.followUpHint} bind:value={day} />
		{#if takesPayment}
			<fieldset class="payment" data-testid="payment">
				<legend>{SALES.paymentTitle}</legend>
				{#if deal.payments?.length}
					<ul>
						{#each deal.payments as p (p.id)}
							<li>
								<span>{SALES.paymentLine(toman(p.amount_rial), jalaliDay(p.paid_on), p.reference, p.verified_by)}</span>
								<Button variant="quiet" disabled={!voidReason.trim() || busy} onclick={() => void voidOne(p.id)}>{SALES.paymentVoid}</Button>
							</li>
						{/each}
					</ul>
					<TextField id="sales-pay-void" label={SALES.paymentVoidReason} bind:value={voidReason} maxlength={200} />
					<p class="note">{SALES.paymentAdd}</p>
				{:else}
					<p class="note">{SALES.paymentNone}</p>
				{/if}
				<NumberField id="sales-pay-amount" label={CRM.closeDealAmount} bind:value={amount} min={1} />
				<p class="note" aria-live="polite">{echo ? CRM.paymentEcho(faDigits(echo)) : ''}</p>
				<DatePicker id="sales-pay-day" label={CRM.paymentDay} bind:value={paidOn} />
				<TextField id="sales-pay-ref" label={CRM.paymentReference} hint={CRM.paymentReferenceHint} bind:value={reference} maxlength={120} dir="ltr" />
				{#if evidence === 'partial'}<p class="note">{CRM.paymentIncomplete}</p>{:else if evidence !== 'empty'}<p class="note">{CRM.closeDealConfirm}</p>{/if}
			</fieldset>
		{/if}
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{SALES.cancel}</Button>
		<Button type="submit" form="sales-row" variant="primary" loading={busy} disabled={!editValid(edit) || evidence === 'partial'}>{evidence === 'empty' ? SALES.save : CRM.closeDealSubmit}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.payment {
		display: grid;
		gap: var(--space-gap-stack);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		min-inline-size: 0;
	}
	.payment ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
