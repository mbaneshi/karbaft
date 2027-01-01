<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import Checkbox from '$lib/components/Checkbox.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Field from '$lib/components/Field.svelte';
	import NumberField from '$lib/components/NumberField.svelte';
	import Select from '$lib/components/Select.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';
	import { Earlier, NotKnown, once } from '$lib/once';
	import { CRM } from '../../routes/crm/messages';

	/** A whole piece: the heading is the document's (`lib/screens/crm-notice.json`). */
	let {
		run = runCommand
	}: { run?: typeof runCommand } = $props();

	/**
	 * One message to several clients. Nothing goes out by itself: the person
	 * picks the kind and the clients, reads the preview and confirms once.
	 * Changing anything greys the preview out until it is asked for again.
	 * Confirmed messages go out a
	 * few at a time; the list below says who got it and can be stopped. A
	 * channel is only a name here: a new one needs no change on this screen.
	 */
	interface Client {
		business: string;
		name: string;
		category: string;
		channel: string | null;
		why: string | null;
	}
	interface Preview {
		recipients: { business: string; name: string; channel: string; text: string }[];
		left_out: { name: string; why: string }[];
		sms_parts: number;
		cost_rial: number | null;
		daily_cap: number;
	}
	interface Sent {
		business: string;
		name: string;
		channel: string;
		state: string;
		why: string | null;
	}

	let clients = $state<Client[] | null>(null);
	let failure = $state('');
	let chosen = $state<Record<string, boolean>>({});
	let kind = $state('service');
	let trade = $state('');
	let dailyCap = $state(0);
	let body = $state('');
	let price = $state<number | null>(null);
	let preview = $state<Preview | null>(null);
	/** What the preview was asked for: anything else makes it out of date. */
	let previewOf = $state('');
	let textarea = $state<HTMLTextAreaElement>();
	let confirming = $state(false);
	let busy = $state(false);
	let messages = $state<Sent[]>([]);
	/** Names this notice: confirming it twice adds nobody. */
	let key = $state('');

	const message = (e: unknown) =>
		e instanceof NotKnown ? KIT.notKnown : e instanceof Earlier ? KIT.earlier : e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
	const trades = $derived([...new Set((clients ?? []).map((c) => c.category).filter(Boolean))]);
	const shown = $derived((clients ?? []).filter((c) => !trade || c.category === trade));
	const picked = $derived((clients ?? []).filter((c) => c.channel && chosen[c.business]).map((c) => c.business));
	const why = (code: string) => CRM.noticeWhy[code] ?? code;
	const channelName = (c: string) => CRM.noticeChannel[c] ?? c;

	async function load() {
		failure = '';
		try {
			const res = await runCommand<{ clients: Client[]; daily_cap: number; sms_part_rial: number | null }>('crm.notice.clients', { kind });
			clients = res.clients;
			dailyCap = res.daily_cap;
			price ??= res.sms_part_rial;
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		load();
	});
	// The latest notice, so that one still going can be seen and stopped.
	$effect(() => {
		refresh().catch(() => undefined);
	});

	/** Puts the name's placeholder where the cursor is. */
	function addName() {
		const at = textarea?.selectionStart ?? body.length;
		const end = textarea?.selectionEnd ?? at;
		body = body.slice(0, at) + CRM.noticeNameToken + body.slice(end);
		textarea?.focus();
	}

	function chooseShown() {
		for (const c of shown) if (c.channel) chosen[c.business] = true;
	}

	const input = () => ({ kind, body, businesses: picked, ...(price == null ? {} : { sms_part_rial: price }) });
	const stale = $derived(!!preview && previewOf !== JSON.stringify(input()));

	async function see() {
		failure = '';
		busy = true;
		try {
			const asked = input();
			preview = await runCommand<Preview>('crm.notice.preview', asked);
			previewOf = JSON.stringify(asked);
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	const result = (which?: string) => runCommand<{ key: string | null; messages: Sent[] }>('crm.notice.result', which ? { key: which } : {});

	/**
	 * Goes to each client once (`$lib/once`): the key stays until a definite answer.
	 * The server says "fine" to a key it knows whoever is asked for now, so after a
	 * try whose answer never came its stored list says who is in it. If that is not
	 * who was asked for, whoever gets this text already is no longer chosen: sent again, it
	 * goes to the rest and to nobody twice.
	 */
	async function send() {
		confirming = false;
		if (!preview || stale) return;
		failure = '';
		busy = true;
		try {
			const businesses = preview.recipients.map((r) => r.business);
			const sent = await once(
				'crm.notice.send',
				'new',
				async (id) => {
					await run('crm.notice.send', { key: id, ...input(), businesses, confirmed: businesses.length });
					return id;
				},
				{
					// Next month's notice may have the same words for the same people.
					letGoAfter: 24 * 60 * 60 * 1000,
					// Another text under a known key is an error on the key itself.
					conflict: (e) => Object.keys(e.error_codes ?? {}).some((field) => field === 'key' || field === '/key'),
					mine: async (id, retried) => {
						if (!retried) return true;
						const { messages: in_it } = await result(id);
						const listed = new Set(in_it.map((m) => m.business));
						if (listed.size === businesses.length && businesses.every((b) => listed.has(b))) return true;
						// Stopped, left out or failed: that one did not get it, and stays chosen. `unknown` may have it.
						for (const m of in_it) if (!['stopped', 'left', 'failed'].includes(m.state)) chosen[m.business] = false;
						return false;
					}
				}
			);
			preview = null;
			await refresh(sent);
		} catch (e) {
			failure = message(e);
			if (e instanceof Earlier) preview = null;
			// It may stand by now: the latest notice is read again, and what is shown stays if that fails.
			if (e instanceof Earlier || e instanceof NotKnown) refresh().catch(() => undefined);
		} finally {
			busy = false;
		}
	}

	async function refresh(which?: string) {
		const res = await result(which);
		key = res.key ?? '';
		messages = res.messages;
	}

	async function stop() {
		failure = '';
		try {
			await run('crm.notice.stop', { key });
			await refresh(key);
		} catch (e) {
			failure = message(e);
		}
	}
</script>

{#if failure}<ErrorPanel message={failure} onretry={clients ? undefined : load} />{/if}

{#if !clients}
	{#if !failure}<Skeleton />{/if}
{:else if clients.length === 0}
	<EmptyState title={CRM.noticeNone} />
{:else}
	<Write>
	<section class="box" aria-labelledby="notice-who">
		<h2 id="notice-who">{CRM.noticeWho}</h2>
		<Select id="notice-kind" label={CRM.noticeKind} bind:value={kind} hint={CRM.noticeKindHint} options={[{ value: 'service', label: CRM.noticeKinds.service }, { value: 'offer', label: CRM.noticeKinds.offer }]} onchange={() => (chosen = {})} />
		<div class="row">
			{#if trades.length > 0}
				<Select id="notice-trade" label={CRM.noticeTrade} bind:value={trade} options={[{ value: '', label: CRM.noticeAllTrades }, ...trades.map((t) => ({ value: t, label: t }))]} />
			{/if}
			<Button variant="quiet" onclick={chooseShown}>{CRM.noticeChooseShown}</Button>
		</div>
		<ul>
			{#each shown as c (c.business)}
				<li>
					<Checkbox id="notice-{c.business}" label={c.name} disabled={!c.channel} checked={!!chosen[c.business]} onchange={(on) => (chosen[c.business] = on)} />
					<Badge tone={c.channel ? 'info' : 'warning'}>{c.channel ? channelName(c.channel) : why(c.why ?? '')}</Badge>
				</li>
			{/each}
		</ul>
	</section>

	<section class="box">
		<Field id="notice-body" label={CRM.noticeText} hint={CRM.noticeTextHint}>
			{#snippet control({ id, describedby })}
				<textarea {id} aria-describedby={describedby} rows="6" maxlength="600" bind:this={textarea} bind:value={body}></textarea>
			{/snippet}
		</Field>
		<Button onclick={addName}>{CRM.noticeName}</Button>
		<NumberField id="notice-price" label={CRM.noticePrice} bind:value={price} min={0} steppers={false} />
		<Button disabled={busy || !body.trim() || picked.length === 0} onclick={see}>{CRM.noticePreview(faDigits(picked.length))}</Button>
	</section>

	{#if preview}
		{#if stale}<p class="hint" role="status">{CRM.noticeStale}</p>{/if}
		<section class="box preview" class:stale data-testid="notice-preview" aria-label={CRM.noticePreviewTitle}>
			<p>{CRM.noticeCount(faDigits(preview.recipients.length))}</p>
			{#if preview.sms_parts > 0}
				<p>{CRM.noticeCost(faDigits(preview.sms_parts), preview.cost_rial == null ? null : faDigits(preview.cost_rial))}</p>
			{/if}
			<p class="hint">{CRM.noticeCap(faDigits(preview.daily_cap))}</p>
			{#each [...new Set(preview.recipients.map((r) => r.channel))] as channel (channel)}
				{@const first = preview.recipients.find((r) => r.channel === channel)}
				<p>{CRM.noticeExample(channelName(channel), faDigits(preview.recipients.filter((r) => r.channel === channel).length))}</p>
				<blockquote>{first?.text}</blockquote>
			{/each}
			{#if preview.left_out.length}
				<h3>{CRM.noticeLeftOut(faDigits(preview.left_out.length))}</h3>
				<ul>
					{#each preview.left_out as l, i (i)}<li>{l.name}: {why(l.why)}</li>{/each}
				</ul>
			{/if}
			<Button variant="primary" disabled={busy || stale || preview.recipients.length === 0} onclick={() => (confirming = true)}>{CRM.noticeSend(faDigits(preview.recipients.length))}</Button>
		</section>
	{/if}
	</Write>
{/if}

{#if messages.length}
	<section class="box" aria-labelledby="notice-got" data-testid="notice-result">
		<h2 id="notice-got">{CRM.noticeGot}</h2>
		<p role="status">{CRM.noticeProgress(faDigits(messages.filter((m) => m.state === 'sent').length), faDigits(messages.length))}</p>
		<ul>
			{#each messages as m, i (i)}
				<li>
					{m.name}
					<Badge tone={m.state === 'sent' || m.state === 'pending' ? 'info' : 'warning'}>{CRM.noticeState[m.state] ?? m.state}</Badge>
					{#if m.why}<span class="hint">{why(m.why)}</span>{/if}
				</li>
			{/each}
		</ul>
		<p class="hint">{CRM.noticeResultHint}</p>
		<div class="row">
			{#if messages.some((m) => m.state === 'waiting')}
				<Write><Button variant="quiet" onclick={stop}>{CRM.noticeStop}</Button></Write>
			{/if}
			<Button variant="quiet" onclick={() => refresh(key).catch((e) => (failure = message(e)))}>{CRM.noticeRefresh}</Button>
		</div>
	</section>
{/if}

<Dialog bind:open={confirming} title={CRM.noticeConfirm(faDigits(preview?.recipients.length ?? 0))}>
	<Button variant="primary" onclick={send}>{CRM.noticeSend(faDigits(preview?.recipients.length ?? 0))}</Button>
</Dialog>

<style>
	.box {
		display: grid;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-section);
		justify-items: start;
	}
	h2,
	h3,
	p {
		margin: 0;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: var(--space-gap-stack);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.4rem;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.6rem;
	}
	/* The field takes the column, not the width of its own content. */
	.box :global(.kit-field:has(textarea)) {
		justify-self: stretch;
	}
	.preview {
		justify-self: stretch;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.preview.stale {
		opacity: 0.45;
		filter: grayscale(1);
	}
	textarea {
		box-sizing: border-box;
		width: 100%;
		font: inherit;
		padding: 0.6rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		color: inherit;
	}
	blockquote {
		margin: 0;
		padding: 0.6rem var(--space-inset-card);
		white-space: pre-wrap;
		background: var(--color-surface-raised);
		border-radius: var(--radius-card);
	}
	.hint {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
