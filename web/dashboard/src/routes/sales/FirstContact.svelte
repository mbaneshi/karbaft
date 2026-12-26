<script lang="ts">
	import { may } from '$lib/session.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { addStarterTexts, markContacted, prepareFirstContact, type ContactWay } from '$lib/api/crm';
	import { Button, DatePicker, Select } from '$lib/components';
	import Field from '$lib/components/Field.svelte';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '$lib/messages/sales';
	import { toUtc } from '$lib/widgets/datetime';
	import { dayIn } from '../crm/logic';

	/**
	 * The first contact, made by a person: a prepared text to edit and copy,
	 * and a record that they sent it. Nothing here sends anything. A deal the
	 * server refuses (said no, not chosen yet, already contacted) has no box.
	 */
	let { opportunity, tz, onsent }: { opportunity: string; tz: string; onsent: () => void } = $props();

	let text = $state('');
	let box = $state<'none' | 'no-text' | 'ready'>('none');
	let way = $state('phone');
	let day = $state<string | null>(null);
	let busy = $state(false);
	let note = $state('');
	let failure = $state('');
	let area = $state<HTMLTextAreaElement>();

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const ways = $derived(Object.entries(SALES.ways).map(([value, label]) => ({ value, label })));

	const unnamed = $derived(text.includes('[نام شما]'));

	function load(id: string) {
		return prepareFirstContact(id).then(
			(r) => {
				if ('text' in r) {
					text = r.text;
					box = 'ready';
				} else box = r.refused === 'no_text' ? 'no-text' : 'none';
			},
			(e) => (failure = message(e))
		);
	}

	$effect(() => {
		day = dayIn(new Date(Date.now() + 3 * 86_400_000), tz);
		void load(opportunity);
	});

	async function starters() {
		busy = true;
		failure = '';
		try {
			await addStarterTexts();
			await load(opportunity);
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	async function copy() {
		try {
			await navigator.clipboard.writeText(text);
			note = SALES.copied;
		} catch {
			// Plain http has no clipboard: select it for a copy by hand.
			area?.select();
			note = SALES.copyByHand;
		}
	}

	async function sent() {
		if (!text.trim() || unnamed || !day || busy) return;
		busy = true;
		failure = '';
		try {
			const res = await markContacted(opportunity, way as ContactWay, text, toUtc({ day, hour: 9, minute: 0 }, tz));
			if ('refused' in res) failure = SALES.contactRefused;
			else onsent();
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if box === 'no-text'}
	<p class="note">{SALES.noText} {SALES.addTextsHint}</p>
	<div class="row">
		{#if may('crm_growth_asset:write')}<Button loading={busy} onclick={() => void starters()}>{SALES.addTexts}</Button>{/if}
	</div>
{:else if box === 'ready'}
	<section class="first" data-testid="first-contact" aria-labelledby="sales-first">
		<h3 id="sales-first">{SALES.firstContact}</h3>
		<Field id="sales-first-text" label={SALES.firstText} hint={SALES.firstHint}>
			{#snippet control(c)}
				<textarea id={c.id} class="kit-input" rows="8" maxlength={1800} aria-describedby={c.describedby} bind:value={text} bind:this={area}></textarea>
			{/snippet}
		</Field>
		{#if unnamed}<p class="note">{SALES.senderBlank}</p>{/if}
		<div class="row">
			<Button disabled={unnamed} onclick={() => void copy()}>{SALES.copy}</Button>
			<span aria-live="polite">{note}</span>
		</div>
		<Select id="sales-first-way" label={SALES.way} options={ways} bind:value={way} />
		<DatePicker id="sales-first-day" label={SALES.followUpDay} bind:value={day} />
		<div class="row">
			<Button variant="primary" loading={busy} disabled={!text.trim() || unnamed || !day} onclick={() => void sent()}>{SALES.iSent}</Button>
		</div>
	</section>
{/if}
{#if failure}<p class="error" role="alert">{failure}</p>{/if}

<style>
	.first {
		display: grid;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.first h3,
	.note {
		margin: 0;
	}
	textarea {
		inline-size: 100%;
		min-inline-size: 0;
		resize: vertical;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-stack);
	}
	.note {
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
