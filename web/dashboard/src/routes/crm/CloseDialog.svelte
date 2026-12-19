<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { markWon } from '$lib/api/crm';
	import { Button, Dialog, TextField } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { tomanToRial } from './logic';
	import { CRM } from './messages';
	import { refusalMessage } from './queue/logic';

	/**
	 * «قرارداد بستیم»: `crm.opportunity.mark_won`. The amount is optional and
	 * typed in toman; the server stores rials. A refusal shows its copy and
	 * leaves the page as it was (no `ondone`).
	 */
	let {
		open = $bindable(false),
		opportunity,
		ondone
	}: { open?: boolean; opportunity: { id: string; title: string }; ondone: () => void } = $props();

	let amount = $state('');
	let busy = $state(false);
	let failure = $state('');

	// Each opening starts clean: Cancel, Escape or a close after a refusal
	// leaves nothing typed or shown for the next time.
	$effect.pre(() => {
		if (!open) {
			amount = '';
			failure = '';
		}
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		// Enter while a save is in flight: one call only.
		if (busy) return;
		failure = '';
		const rial = tomanToRial(amount);
		if (rial === null) {
			failure = CRM.closeDealBadAmount;
			return;
		}
		busy = true;
		try {
			const res = await markWon(opportunity.id, rial);
			if ('refused' in res) {
				failure = refusalMessage(res.refused);
				return;
			}
			amount = '';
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
		<TextField id="crm-close-amount" label={CRM.closeDealAmount} hint={CRM.closeDealHint} bind:value={amount} inputmode="numeric" dir="ltr" />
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
