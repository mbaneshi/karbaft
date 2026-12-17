<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { draftOutreach } from '$lib/api/crm';
	import { Button, Dialog } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { listAll } from './data';
	import { CRM } from './messages';
	import { channelLabel, refusalMessage } from './queue/logic';

	/**
	 * «پیش‌نویس پیام»: pick a channel and an approved message asset (and a
	 * contact for bale and sms); `crm.outreach.draft` fills the template and the
	 * draft waits in the approval queue. Nothing is sent from here.
	 */
	let {
		open = $bindable(false),
		opportunity,
		ondone
	}: { open?: boolean; opportunity: { id: string; title: string; business: string }; ondone: () => void } = $props();

	// Isolate the Latin tag so the RTL option cannot reorder it.
	const LRI = String.fromCharCode(0x2066);
	const PDI = String.fromCharCode(0x2069);
	let channel = $state('manual');
	let tag = $state('');
	let contact = $state('');
	let assets = $state<{ tag: string; title: string }[]>([]);
	let contacts = $state<{ id: string; name: string }[]>([]);
	let busy = $state(false);
	let failure = $state('');
	let loaded = $state(false);

	const needsContact = $derived(channel !== 'manual');
	const ready = $derived(!!tag && (!needsContact || !!contact));

	async function load() {
		failure = '';
		try {
			const [a, c] = await Promise.all([listAll('crm_growth_asset'), listAll('crm_contact')]);
			assets = a.items
				.filter((r) => r.data.kind === 'message' && ['approved', 'published'].includes(String(r.data.status)))
				.map((r) => ({ tag: String(r.data.tag ?? ''), title: String(r.data.title ?? r.data.tag ?? '') }));
			contacts = c.items.filter((r) => r.data.business === opportunity.business).map((r) => ({ id: r.id, name: String(r.data.name ?? '') }));
			loaded = true;
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		if (open && !loaded) void load();
	});

	// Closing clears the form; the page also keys this component on the opportunity.
	$effect(() => {
		if (!open) {
			channel = 'manual';
			tag = '';
			contact = '';
			failure = '';
		}
	});

	async function create(e: SubmitEvent) {
		e.preventDefault();
		if (!ready) return;
		busy = true;
		failure = '';
		try {
			const input = { opportunity: opportunity.id, asset_tag: tag, channel, ...(needsContact ? { contact } : {}) };
			const res = await draftOutreach(input);
			if ('refused' in res) {
				failure = refusalMessage(res.refused);
				return;
			}
			open = false;
			ondone();
		} catch (err) {
			failure = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={CRM.draftTitle(opportunity.title)}>
	<form id="crm-draft" class="form" onsubmit={create}>
		<div class="field">
			<label for="crm-draft-channel">{CRM.channel}</label>
			<select id="crm-draft-channel" class="kit-input" bind:value={channel}>
				{#each ['manual', 'bale', 'sms'] as c (c)}<option value={c}>{channelLabel(c)}</option>{/each}
			</select>
		</div>
		<div class="field">
			<label for="crm-draft-asset">{CRM.draftAsset}</label>
			<select id="crm-draft-asset" class="kit-input" bind:value={tag}>
				<option value="">{CRM.choose}</option>
				{#each assets as a (a.tag)}<option value={a.tag}>{a.title} ({LRI}{a.tag}{PDI})</option>{/each}
			</select>
			{#if loaded && assets.length === 0}<p class="hint">{CRM.draftNoAssets}</p>{/if}
		</div>
		{#if needsContact}
			<div class="field">
				<label for="crm-draft-contact">{CRM.draftContact}</label>
				<select id="crm-draft-contact" class="kit-input" bind:value={contact}>
					<option value="">{CRM.choose}</option>
					{#each contacts as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
				</select>
				{#if loaded && contacts.length === 0}<p class="hint">{CRM.draftNoContact}</p>{/if}
			</div>
		{/if}
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-draft" variant="primary" loading={busy} disabled={!ready}>{CRM.draftCreate}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.field {
		display: grid;
		gap: 0.25rem;
	}
	.hint {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
