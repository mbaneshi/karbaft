<script lang="ts">
	import { untrack } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { updateEntity } from '$lib/api/entities';
	import { Button, DatePicker, Dialog, Select, TextField } from '$lib/components';
	import type { Option } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '$lib/messages/sales';
	import { applyEdit, editOf, editValid, type Deal } from './logic';
	import type { Stage } from '../crm/logic';

	/**
	 * Change a deal's stage and next follow-up from its row: one update of the
	 * opportunity through its own command, so the history has the step. A lost
	 * deal needs its reason. On any error nothing is written.
	 */
	let {
		open = $bindable(false),
		deal,
		stages,
		ownerFields = false,
		tz,
		ondone
	}: {
		open?: boolean;
		deal: Deal;
		stages: Option[];
		/** Whether this site's deals have an owner and a next action to edit. */
		ownerFields?: boolean;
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
	let busy = $state(false);
	let failure = $state('');

	const edit = $derived({ stage: stage as Stage, day, lostReason, owner, nextAction });
	const name = $derived(deal.business || deal.title);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!editValid(edit)) return;
		const data = applyEdit(deal, edit, tz);
		if (!data) {
			open = false;
			return;
		}
		busy = true;
		failure = '';
		try {
			await updateEntity('crm_opportunity', deal.id, data, deal.row.version);
			open = false;
			ondone(name);
		} catch (err) {
			failure = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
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
		<DatePicker id="sales-row-day" label={SALES.followUpDay} hint={SALES.followUpHint} bind:value={day} />
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{SALES.cancel}</Button>
		<Button type="submit" form="sales-row" variant="primary" loading={busy} disabled={!editValid(edit)}>{SALES.save}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
