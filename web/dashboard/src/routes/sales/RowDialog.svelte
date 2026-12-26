<script lang="ts">
	import { untrack } from 'svelte';
	import { COMMA } from '$lib/i18n';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { updateEntity } from '$lib/api/entities';
	import { recordPayment, setNextStep, voidPayment } from '$lib/api/crm';
	import { Button, DatePicker, Dialog, NumberField, Select, TextField } from '$lib/components';
	import type { Option } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { may, session } from '$lib/session.svelte';
	import { isForeign } from '$lib/money';
	import { MONEY } from '$lib/messages/money';
	import { SALES } from '$lib/messages/sales';
	import FirstContact from './FirstContact.svelte';
	import Offer from './Offer.svelte';
	import { applyEdit, editOf, editValid, stepChange, stepOff, type Deal } from './logic';
	import { CUSTOMER, paymentOf, tomanEcho, type Stage } from '../crm/logic';
	import { tomanDigits } from './money';
	import { CRM } from '../crm/messages';
	import { refusalMessage } from '../crm/queue/logic';
	import { faDigits } from '$lib/components/digits';
	import { jalali, jalaliDay } from '$lib/jalali';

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
		steps = [],
		foundBy = {},
		tz,
		ondone,
		onchange = () => {}
	}: {
		open?: boolean;
		deal: Deal;
		stages: Option[];
		/** Whether this site's deals have an owner and a next action to edit. */
		ownerFields?: boolean;
		/** The acquisition sources to choose from; empty on a site without the field. */
		sources?: Option[];
		/** The next steps to choose from; empty on a site without the field. */
		steps?: Option[];
		/** The labels of a business's source. */
		foundBy?: Record<string, string>;
		tz: string;
		ondone: (title: string, said?: string) => void;
		/** An offer was made ready or withdrawn: the desk behind reads again. */
		onchange?: () => void;
	} = $props();

	// The dialog is keyed by the deal and its version, so the first values are the right ones.
	const start = untrack(() => editOf(deal, tz));
	let stage = $state<string>(start.stage);
	let day = $state<string | null>(start.day);
	let lostReason = $state(start.lostReason);
	let owner = $state(start.owner);
	let nextAction = $state(start.nextAction);
	let source = $state(start.source);
	let step = $state(untrack(() => deal.step));
	/** The offer's state as its box read it; undefined until then. */
	let live = $state<string | null | undefined>(undefined);
	const offerState = $derived(live !== undefined ? live : deal.offer === undefined ? undefined : (deal.offer?.state ?? null));
	/** "Send the offer" is a step only while there is one to send. */
	const offered = $derived(steps.filter((s) => s.value !== 'send_offer' || offerState === 'ready' || deal.step === 'send_offer'));
	const off = $derived(stepOff(step, offerState));
	let stepReason = $state(untrack(() => deal.stepReason));
	const stepIncomplete = $derived(step === 'not_suitable' && !stepReason.trim());
	let amount = $state<number | null>(null);
	let paidOn = $state<string | null>(null);
	let reference = $state('');
	let voidReason = $state('');
	let busy = $state(false);
	let failure = $state('');

	const edit = $derived({ stage: stage as Stage, day, lostReason, owner, nextAction, source });
	const name = $derived(deal.business || deal.title);
	const takesPayment = $derived(deal.payments !== null && CUSTOMER.includes(stage as Stage));
	// Recording and voiding have a permission of their own; the list is read by all who open the deal.
	const records = may('crm_payment:write');
	// Typed in toman; `tomanToRial`, inside `paymentOf`, is the only conversion.
	const typed = $derived(amount === null ? '' : String(amount));
	const evidence = $derived(takesPayment && records ? paymentOf(typed, paidOn, reference) : 'empty');
	const echo = $derived(tomanEcho(typed));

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
		if (!editValid(edit) || stepIncomplete || busy) return;
		if (evidence === 'partial') {
			failure = CRM.paymentIncomplete;
			return;
		}
		const data = applyEdit(deal, edit, tz);
		const chosen = steps.length ? stepChange(deal, step, stepReason) : null;
		if (!data && !chosen && evidence === 'empty') {
			open = false;
			return;
		}
		busy = true;
		failure = '';
		try {
			// The edit first: a payment on a deal already at a customer stage moves nothing.
			if (data) await updateEntity('crm_opportunity', deal.id, data, deal.row.version);
			if (chosen) {
				const res = await setNextStep(deal.id, chosen.step, chosen.reason);
				if ('refused' in res) {
					failure = refusalMessage(res.refused);
					return;
				}
			}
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
		<section class="why" data-testid="why" aria-labelledby="sales-why">
			<h3 id="sales-why">{SALES.why}</h3>
			<dl>
				{#if deal.found.source || deal.found.at}
					<dt>{SALES.foundOn}</dt>
					<dd>
						{[foundBy[deal.found.source] ?? deal.found.source, deal.found.at ? jalali(deal.found.at) : ''].filter(Boolean).join(COMMA)}
						{#if deal.found.restrictions}<span class="licence" dir="auto">{deal.found.restrictions}</span>{/if}
					</dd>
				{/if}
				<dt>{SALES.finding}</dt>
				<dd>{deal.found.finding || SALES.noFinding}</dd>
				<dt>{SALES.missingTitle}</dt>
				<dd>{deal.missing.length ? deal.missing.map((m) => SALES.missing[m]).join(COMMA) : SALES.missingNone}</dd>
			</dl>
			{#if steps.length}
				<Select id="sales-row-step" label={SALES.nextStep} options={offered} bind:value={step} />
				{#if off}<p class="note" data-testid="step-off">{SALES.offer.stepOffLine(steps.find((s) => s.value === step)?.label ?? step, SALES.offer.stepOff[off])}</p>{/if}
				{#if step === 'not_suitable'}
					<TextField id="sales-row-step-reason" label={SALES.stepReason} hint={SALES.stepReasonHint} bind:value={stepReason} required maxlength={200} />
				{/if}
			{/if}
		</section>
		{#if steps.length && deal.step !== 'none' && deal.step !== 'not_suitable'}
			<FirstContact
				opportunity={deal.id}
				{tz}
				onsent={() => {
					open = false;
					ondone(name, SALES.sentSaved(name));
				}}
			/>
		{/if}
		{#if isForeign(session.currency)}
			<!-- Offers and payments count in whole rials: closed on any other currency. -->
			<p role="status">{MONEY.closed}</p>
		{/if}
		{#if stage !== 'lost' && session.currency === 'IRR'}
			<Offer
				opportunity={deal.id}
				{tz}
				solution={String(deal.row.data.recommended_solution ?? '')}
				bind:current={live}
				{onchange}
				onsent={() => {
					open = false;
					ondone(name, SALES.sentSaved(name));
				}}
			/>
		{/if}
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
		{#if takesPayment && session.currency === 'IRR'}
			<fieldset class="payment" data-testid="payment">
				<legend>{SALES.paymentTitle}</legend>
				{#if deal.payments?.length}
					<ul>
						{#each deal.payments as p (p.id)}
							<li>
								<span>{SALES.paymentLine(tomanDigits(p.amount_rial), jalaliDay(p.paid_on), p.reference, p.verified_by)}</span>
								{#if records}<Button variant="quiet" disabled={!voidReason.trim() || busy} onclick={() => void voidOne(p.id)}>{SALES.paymentVoid}</Button>{/if}
							</li>
						{/each}
					</ul>
					{#if records}
						<TextField id="sales-pay-void" label={SALES.paymentVoidReason} bind:value={voidReason} maxlength={200} />
						<p class="note">{SALES.paymentAdd}</p>
					{/if}
				{:else}
					<p class="note">{SALES.paymentNone}</p>
				{/if}
				{#if records}
				<NumberField id="sales-pay-amount" label={CRM.closeDealAmount} bind:value={amount} min={1} steppers={false} />
				<p class="note" aria-live="polite">{echo ? CRM.paymentEcho(faDigits(echo)) : ''}</p>
				<DatePicker id="sales-pay-day" label={CRM.paymentDay} bind:value={paidOn} />
				<TextField id="sales-pay-ref" label={CRM.paymentReference} hint={CRM.paymentReferenceHint} bind:value={reference} maxlength={120} dir="ltr" />
				{#if evidence === 'partial'}<p class="note">{CRM.paymentIncomplete}</p>{:else if evidence !== 'empty'}<p class="note">{CRM.closeDealConfirm}</p>{/if}
				{/if}
			</fieldset>
		{/if}
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{SALES.cancel}</Button>
		<Button type="submit" form="sales-row" variant="primary" loading={busy} disabled={!editValid(edit) || stepIncomplete || evidence === 'partial'}>{evidence === 'empty' ? SALES.save : CRM.closeDealSubmit}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.why {
		display: grid;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.why :is(h3, dl, dd) {
		margin: 0;
	}
	.why dt {
		color: var(--color-text-muted);
	}
	.why dd {
		overflow-wrap: anywhere;
	}
	.licence {
		display: block;
		color: var(--color-text-muted);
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
