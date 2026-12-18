<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { logReply } from '$lib/api/crm';
	import { Button, Checkbox, Dialog } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { CRM } from './messages';

	/**
	 * «ثبت پاسخ / درخواست توقف»: `crm.outreach.log_reply`. With the stop box
	 * the business becomes «do not contact» and nothing more is approved for it.
	 */
	let {
		open = $bindable(false),
		opportunity,
		ondone
	}: { open?: boolean; opportunity: { id: string; title: string }; ondone: (stopped: boolean) => void } = $props();

	let stop = $state(false);
	let busy = $state(false);
	let failure = $state('');

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		failure = '';
		try {
			await logReply(opportunity.id, stop);
			const stopped = stop;
			stop = false;
			open = false;
			ondone(stopped);
		} catch (err) {
			failure = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={CRM.replyTitle(opportunity.title)}>
	<form id="crm-reply" class="form" onsubmit={save}>
		<Checkbox id="crm-reply-stop" label={CRM.replyStop} hint={CRM.replyStopHint} bind:checked={stop} />
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-reply" variant="primary" loading={busy}>{CRM.save}</Button>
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
