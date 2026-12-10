<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import { Button, DatePicker, Dialog, Select } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import Textarea from '$lib/widgets/Textarea.svelte';
	import { toUtc } from '$lib/widgets/datetime';
	import { CRM } from './messages';

	/**
	 * Log an activity on an opportunity through `crm.log_activity`: one
	 * command, one transaction. A next follow-up set here also becomes the
	 * opportunity's; on any error nothing is written.
	 */
	let {
		open = $bindable(false),
		opportunity,
		kinds,
		tz,
		ondone
	}: {
		open?: boolean;
		opportunity: { id: string; title: string };
		kinds: Record<string, string>;
		tz: string;
		ondone: () => void;
	} = $props();

	let kind = $state('call');
	let summary = $state('');
	let next = $state<string | null>(null);
	let busy = $state(false);
	let failure = $state('');

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const options = $derived(Object.entries(kinds).map(([value, label]) => ({ value, label })));

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		failure = '';
		try {
			await runCommand('crm.log_activity', {
				data: {
					opportunity: opportunity.id,
					kind,
					occurred_at: new Date().toISOString(),
					summary: summary.trim(),
					next_follow_up: next ? toUtc({ day: next, hour: 9, minute: 0 }, tz) : null
				}
			});
			finish();
		} catch (err) {
			failure = message(err);
		} finally {
			busy = false;
		}
	}

	function finish() {
		summary = '';
		next = null;
		open = false;
		ondone();
	}
</script>

<Dialog bind:open title={CRM.activityFor(opportunity.title)}>
	<form id="crm-activity" class="form" onsubmit={save}>
		<Select id="crm-activity-kind" label={CRM.kind} {options} bind:value={kind} />
		<Textarea id="crm-activity-summary" label={CRM.summary} field={{ maxLength: 2000 }} bind:value={summary} />
		<DatePicker id="crm-activity-next" label={CRM.nextFollowUp} hint={CRM.nextFollowUpHint} bind:value={next} />
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-activity" variant="primary" loading={busy} disabled={!summary.trim()}>
			{CRM.save}
		</Button>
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
