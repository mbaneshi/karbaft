<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import { Badge, Button, Checkbox, Dialog, EmptyState, ErrorPanel, Field, NumberField, PageHeader, Select, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { CRM } from '../messages';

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

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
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

	async function send() {
		confirming = false;
		if (!preview || stale) return;
		failure = '';
		busy = true;
		try {
			const next = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
			const businesses = preview.recipients.map((r) => r.business);
			await runCommand('crm.notice.send', { key: next, ...input(), businesses, confirmed: businesses.length });
			preview = null;
			await refresh(next);
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	async function refresh(which?: string) {
		const res = await runCommand<{ key: string | null; messages: Sent[] }>('crm.notice.result', which ? { key: which } : {});
		key = res.key ?? '';
		messages = res.messages;
	}

	async function stop() {
		failure = '';
		try {
			await runCommand('crm.notice.stop', { key });
			await refresh(key);
		} catch (e) {
			failure = message(e);
		}
	}
</script>

<PageHeader title={CRM.noticeTitle} description={CRM.noticeIntro} />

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
		/* A long unbroken name must not widen the column past a phone. */
		grid-template-columns: minmax(0, 1fr);
		overflow-wrap: anywhere;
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
