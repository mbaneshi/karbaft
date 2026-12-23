<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import { Badge, Button, Checkbox, Dialog, EmptyState, ErrorPanel, Field, NumberField, PageHeader, Select, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { CRM } from '../messages';

	/**
	 * One service notice to several clients. Nothing goes out by itself: the
	 * person picks the clients, reads the preview and confirms once. Changing
	 * the text or the choice throws the preview away.
	 */
	interface Client {
		business: string;
		name: string;
		category: string;
		channel: 'sms' | 'bale' | null;
		why: string | null;
	}
	interface Preview {
		recipients: { business: string; name: string; channel: string; text: string }[];
		left_out: { name: string; why: string }[];
		sms_parts: number;
		cost_rial: number | null;
	}

	let clients = $state<Client[] | null>(null);
	let failure = $state('');
	let chosen = $state<Record<string, boolean>>({});
	let trade = $state('');
	let body = $state('');
	let price = $state<number | null>(null);
	let preview = $state<Preview | null>(null);
	let confirming = $state(false);
	let busy = $state(false);
	let result = $state<{ queued: number; left_out: { name: string; why: string }[] } | null>(null);
	let messages = $state<{ name: string; channel: string; state: string }[]>([]);
	/** Names this notice: pressing send again reaches only those not yet reached. */
	let key = '';

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const trades = $derived([...new Set((clients ?? []).map((c) => c.category).filter(Boolean))]);
	const shown = $derived((clients ?? []).filter((c) => !trade || c.category === trade));
	const picked = $derived((clients ?? []).filter((c) => c.channel && chosen[c.business]).map((c) => c.business));
	const why = (code: string) => CRM.noticeWhy[code] ?? code;

	async function load() {
		failure = '';
		try {
			const res = await runCommand<{ clients: Client[]; sms_part_rial: number | null }>('crm.notice.clients', {});
			clients = res.clients;
			price = res.sms_part_rial;
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		load();
	});

	/** A changed text or choice needs a new preview, and is a new notice. */
	function changed() {
		preview = null;
		result = null;
		key = '';
	}

	function chooseShown() {
		for (const c of shown) if (c.channel) chosen[c.business] = true;
		changed();
	}

	const input = () => ({ body, businesses: picked, ...(price == null ? {} : { sms_part_rial: price }) });

	async function see() {
		failure = '';
		busy = true;
		try {
			preview = await runCommand<Preview>('crm.notice.preview', input());
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	async function send() {
		failure = '';
		busy = true;
		confirming = false;
		try {
			key ||= `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
			result = await runCommand('crm.notice.send', { key, ...input() });
			await refresh();
		} catch (e) {
			failure = message(e);
		} finally {
			busy = false;
		}
	}

	async function refresh() {
		messages = (await runCommand<{ messages: typeof messages }>('crm.notice.result', { key })).messages;
	}
</script>

<PageHeader title={CRM.noticeTitle} description={CRM.noticeIntro} />

{#if failure}<ErrorPanel message={failure} onretry={clients ? undefined : load} />{/if}

{#if !clients}
	{#if !failure}<Skeleton />{/if}
{:else if clients.length === 0}
	<EmptyState title={CRM.noticeNone} />
{:else}
	<section class="box" aria-labelledby="notice-who">
		<h2 id="notice-who">{CRM.noticeWho}</h2>
		<div class="row">
			{#if trades.length > 0}
				<Select id="notice-trade" label={CRM.noticeTrade} bind:value={trade} options={[{ value: '', label: CRM.noticeAllTrades }, ...trades.map((t) => ({ value: t, label: t }))]} />
			{/if}
			<Button variant="quiet" onclick={chooseShown}>{CRM.noticeChooseShown}</Button>
		</div>
		<ul>
			{#each shown as c (c.business)}
				<li>
					<Checkbox id="notice-{c.business}" label={c.name} disabled={!c.channel} checked={!!chosen[c.business]} onchange={(on) => ((chosen[c.business] = on), changed())} />
					<Badge tone={c.channel ? 'info' : 'warning'}>{c.channel ? CRM.noticeChannel[c.channel] : why(c.why ?? '')}</Badge>
				</li>
			{/each}
		</ul>
	</section>

	<section class="box">
		<Field id="notice-body" label={CRM.noticeText} hint={CRM.noticeTextHint}>
			{#snippet control({ id, describedby })}
				<textarea {id} aria-describedby={describedby} rows="4" maxlength="600" bind:value={body} oninput={changed}></textarea>
			{/snippet}
		</Field>
		<NumberField id="notice-price" label={CRM.noticePrice} bind:value={price} min={0} steppers={false} />
		<Button disabled={busy || !body.trim() || picked.length === 0} onclick={see}>{CRM.noticePreview(faDigits(picked.length))}</Button>
	</section>

	{#if preview}
		<section class="box" data-testid="notice-preview">
			<p>{CRM.noticeCount(faDigits(preview.recipients.length))}</p>
			{#if preview.sms_parts > 0}
				<p>{CRM.noticeCost(faDigits(preview.sms_parts), preview.cost_rial == null ? null : faDigits(preview.cost_rial))}</p>
			{/if}
			{#if preview.recipients[0]}<blockquote>{preview.recipients[0].text}</blockquote>{/if}
			{#if preview.left_out.length}
				<h3>{CRM.noticeLeftOut}</h3>
				<ul>
					{#each preview.left_out as l (l.name)}<li>{l.name}: {why(l.why)}</li>{/each}
				</ul>
			{/if}
			<Button disabled={busy || preview.recipients.length === 0} onclick={() => (confirming = true)}>{CRM.noticeSend}</Button>
		</section>
	{/if}

	{#if result}
		<section class="box" data-testid="notice-result">
			<p role="status">{CRM.noticeQueued(faDigits(result.queued))}</p>
			{#if result.left_out.length}
				<ul>
					{#each result.left_out as l (l.name)}<li>{l.name}: {why(l.why)}</li>{/each}
				</ul>
			{/if}
			<ul>
				{#each messages as m, i (i)}
					<li>{m.name} <Badge tone={m.state === 'failed' ? 'warning' : 'info'}>{CRM.noticeState[m.state] ?? m.state}</Badge></li>
				{/each}
			</ul>
			<p class="hint">{CRM.noticeResultHint}</p>
			<Button variant="quiet" onclick={() => refresh().catch((e) => (failure = message(e)))}>{CRM.noticeRefresh}</Button>
		</section>
	{/if}
{/if}

<Dialog bind:open={confirming} title={CRM.noticeConfirm(faDigits(preview?.recipients.length ?? 0))}>
	<Button onclick={send}>{CRM.noticeSend}</Button>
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
	textarea {
		width: min(100%, 32rem);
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
