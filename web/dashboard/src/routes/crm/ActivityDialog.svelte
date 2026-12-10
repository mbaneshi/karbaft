<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, getEntity, updateEntity } from '$lib/api/entities';
	import { Button, DatePicker, Dialog, Select } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import Textarea from '$lib/widgets/Textarea.svelte';
	import { toUtc } from '$lib/widgets/datetime';
	import { CRM } from './messages';

	/**
	 * Log an activity on an opportunity. Two audited commands: the activity's
	 * create, then (when a next follow-up is set) the opportunity's update.
	 * If the second fails, the activity stays and the error offers a retry of
	 * just that step (ruling: atomic once the SDK has a Tx handle).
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
	/** Set once the activity exists and only the follow-up step is left. */
	let pendingFollowUp = $state<string | null>(null);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const options = $derived(Object.entries(kinds).map(([value, label]) => ({ value, label })));

	async function moveFollowUp(at: string) {
		const row = await getEntity('crm_opportunity', opportunity.id);
		await updateEntity('crm_opportunity', row.id, { ...row.data, next_follow_up: at }, row.version);
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		failure = '';
		try {
			if (pendingFollowUp === null) {
				const at = next ? toUtc({ day: next, hour: 9, minute: 0 }, tz) : null;
				await createEntity('crm_activity', {
					opportunity: opportunity.id,
					kind,
					occurred_at: new Date().toISOString(),
					summary: summary.trim(),
					next_follow_up: at
				});
				if (!at) return finish();
				pendingFollowUp = at;
			}
			try {
				await moveFollowUp(pendingFollowUp);
			} catch (err) {
				failure = `${CRM.followUpFailed} ${message(err)}`;
				return;
			}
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
		pendingFollowUp = null;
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
		<Button type="submit" form="crm-activity" variant="primary" loading={busy} disabled={!pendingFollowUp && !summary.trim()}>
			{pendingFollowUp ? CRM.retry : CRM.save}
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
