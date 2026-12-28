<script lang="ts">
	import { tick } from 'svelte';
	import { LATIN } from '$lib/i18n';
	import { useReadOnly } from '$lib/readOnly';
	import Write from '$lib/Write.svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { may, session } from '$lib/session.svelte';
	import { MONEY } from '$lib/messages/money';
	import { isForeign, showAmount } from '$lib/money';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { updateEntity } from '$lib/api/entities';
	import { Badge, Button, Dialog, LoadState, PageHeader, Select, TextField, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { trackingLink } from '../fleet/requests/form';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import ActivityDialog from './ActivityDialog.svelte';
	import CloseDialog from './CloseDialog.svelte';
	import DraftDialog from './DraftDialog.svelte';
	import ReplyDialog from './ReplyDialog.svelte';
	import { crmInfo, enumLabels, listAll, siteTz } from './data';
	import { byStage, canCloseDeal, isOverdue, shownStages, stageChoices, stageLabel, type Stage } from './logic';
	import { CRM } from './messages';

	/**
	 * The pipeline: one column per stage. A move is a plain update of the
	 * opportunity through its command, so the audit log has every step.
	 */
	let info = $state<Record<string, EntityInfo> | null>(null);
	let off = $state(false);
	let failure = $state('');
	let opps = $state<EntityRow[] | null>(null);
	let titles = $state<Record<string, string>>({});
	/** Business id → city, for the «ساخت دمو» prefill; empty when it could not be read. */
	let cities = $state<Record<string, string>>({});
	let attempt = $state(0);
	let busy = $state<string | null>(null);

	let lostFor = $state<EntityRow | null>(null);
	let lostOpen = $state(false);
	let lostReason = $state('');
	let activityFor = $state<{ id: string; title: string } | null>(null);
	let activityOpen = $state(false);
	let replyFor = $state<{ id: string; title: string } | null>(null);
	let replyOpen = $state(false);
	let closeFor = $state<{ id: string; title: string } | null>(null);
	let closeOpen = $state(false);
	let draftFor = $state<{ id: string; title: string; business: string } | null>(null);
	let draftOpen = $state(false);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		try {
			const i = await crmInfo();
			if (!i) {
				off = true;
				return;
			}
			info = i;
			const [res, biz] = await Promise.all([listAll('crm_opportunity'), businessCities()]);
			opps = res.items;
			titles = res.refTitles;
			cities = biz;
		} catch (e) {
			failure = message(e);
		}
	}

	async function businessCities(): Promise<Record<string, string>> {
		try {
			const res = await listAll('crm_business');
			return Object.fromEntries(res.items.map((b) => [b.id, String(b.data.city ?? '')]));
		} catch {
			return {};
		}
	}

	/** «ساخت دمو»: the request form, filled from this opportunity. */
	function demoHref(o: EntityRow, title: string): string {
		const biz = typeof o.data.business === 'string' ? o.data.business : '';
		const q = new URLSearchParams({ opp: o.id, business: titles[biz] || title, city: cities[biz] ?? '', pack: 'dental' });
		return `${base}/fleet/requests?${q}`;
	}

	/** The tracking link, only when a demo is attached. */
	function linkOf(o: EntityRow): string | null {
		const tag = typeof o.data.demo_tag === 'string' ? o.data.demo_tag : '';
		const url = typeof o.data.demo_url === 'string' ? o.data.demo_url : '';
		return tag && url ? trackingLink(window.location.origin, tag) : null;
	}

	async function copy(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			toasts.show(CRM.linkCopied, 'success');
		} catch {
			toasts.show(CRM.linkCopyFailed, 'danger');
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	const stageLabels = $derived(enumLabels(info?.crm_opportunity, 'stage'));
	const kindLabels = $derived(enumLabels(info?.crm_activity, 'kind'));
	const tz = $derived(siteTz(info?.crm_opportunity));
	const columns = $derived(opps ? byStage(opps) : null);
	const now = new Date();

	async function move(o: EntityRow, stage: Stage, extra: Record<string, unknown> = {}) {
		if (stage === o.data.stage) return;
		if (stage === 'lost' && !extra.lost_reason) {
			lostFor = o;
			lostReason = '';
			lostOpen = true;
			return;
		}
		busy = o.id;
		let failed = false;
		try {
			const data = { ...o.data, stage, ...extra };
			const res = await updateEntity('crm_opportunity', o.id, data, o.version);
			o.data = data;
			o.version = res.version;
			toasts.show(CRM.moved(String(o.data.title), stageLabels[stage] ?? stage), 'success');
		} catch (e) {
			toasts.show(message(e), 'danger');
			failed = true;
		} finally {
			busy = null;
		}
		if (failed) attempt++;
		// The select was disabled, and the card may now stand in another column: the focus goes back to it.
		await tick();
		if (!document.activeElement || document.activeElement === document.body) document.getElementById(`crm-stage-${o.id}`)?.focus();
	}

	async function confirmLost(e: SubmitEvent) {
		e.preventDefault();
		if (!lostFor || !lostReason.trim()) return;
		lostOpen = false;
		await move(lostFor, 'lost', { lost_reason: lostReason.trim() });
		lostFor = null;
	}

	// Stored in rials (ADR 0003); shown in toman.
	// Opportunity values are minor units of the site's currency: toman on a rial site, as ever.
	const money = (rial: unknown) =>
		typeof rial !== 'number'
			? ''
			: isForeign(session.currency)
				? showAmount(rial, session.currency)
				: CRM.toman(faDigits(Math.trunc(rial / 10).toLocaleString('en-US').replace(/,/g, LATIN ? ',' : '٬')));

	const readOnly = useReadOnly();
</script>

<PageHeader title={CRM.pipeline} description={CRM.pipelineIntro}>
	{#snippet actions()}
		{#if may('crm_outreach:approve')}<Button onclick={() => goto(`${base}/crm/notice`)}>{CRM.noticeMenu}</Button>{/if}
		<Write>{#if may('crm:manage')}<Button icon="table" onclick={() => goto(`${base}/crm/import`)}>{CRM.importAction}</Button>{/if}</Write>
		<Write><Button variant="primary" icon="plus" onclick={() => goto(`${base}/e/crm_opportunity/new`)}>{CRM.newOpportunity}</Button></Write>
	{/snippet}
</PageHeader>

{#if isForeign(session.currency)}
	<p class="note" role="status">{MONEY.closed}</p>
{/if}

{#if off}
	<p class="note">{CRM.off}</p>
{:else}
	<LoadState
		value={columns}
		error={failure}
		onretry={() => void attempt++}
		isEmpty={() => opps?.length === 0}
		emptyTitle={CRM.empty}
		emptyText={readOnly() ? undefined : CRM.emptyText}
		emptyIcon="columns"
		lines={6}
	>
		{#snippet emptyAction()}<Write>{#if may('crm:manage')}<Button variant="primary" onclick={() => goto(`${base}/crm/import`)}>{CRM.importAction}</Button>{/if}</Write>{/snippet}
		{#snippet children(columns)}
	<div class="board" data-testid="pipeline">
		{#each shownStages((s) => columns?.[s].length ?? 0) as stage (stage)}
			<section class="column" aria-labelledby="crm-col-{stage}" data-stage={stage}>
				<h2 id="crm-col-{stage}">
					{stageLabel(stageLabels, stage, CRM.legacyMark)}
					<span class="count">{faDigits(columns[stage].length)}</span>
				</h2>
				<ul>
					{#each columns[stage] as o (o.id)}
						{@const title = String(o.data.title ?? '')}
						{@const at = typeof o.data.next_follow_up === 'string' ? o.data.next_follow_up : ''}
						<li class="card" data-testid="opportunity">
							<a class="title" href="{base}/e/crm_opportunity/{encodeURIComponent(o.id)}">{title}</a>
							{#if typeof o.data.business === 'string'}
								<span class="sub">{titles[o.data.business] ?? ''}</span>
							{/if}
							{#if money(o.data.estimated_value_rial)}<span class="sub">{money(o.data.estimated_value_rial)}</span>{/if}
							{#if at}
								<span class="sub">
									{CRM.followUp}: {jalali(at)}
									{#if !['won', 'lost'].includes(stage) && isOverdue(at, now, tz)}<Badge tone="warning">{CRM.overdue}</Badge>{/if}
								</span>
							{/if}
							{#if linkOf(o)}
								{@const link = linkOf(o) ?? ''}
								<div class="link" data-testid="tracking-link">
									<span class="sub">{CRM.trackingLink}</span>
									<code dir="ltr">{link}</code>
									<Button variant="quiet" icon="copy" onclick={() => void copy(link)}>{CRM.copyLink}</Button>
									{#if may('fleet:request')}<span class="sub">{CRM.linkCaveat} <a href="{base}/fleet/requests">{CRM.linkCaveatLink}</a></span>{/if}
								</div>
							{/if}
							<Write>
							<Select
								id="crm-stage-{o.id}"
								label={CRM.stage}
								options={stageChoices(stageLabels, stage, CRM.legacyMark)}
								value={stage}
								disabled={busy === o.id}
								onchange={(v) => void move(o, v as Stage)}
							/>
							{#if !o.data.demo_url && may('fleet:request')}
								<Button variant="quiet" icon="plus" onclick={() => goto(demoHref(o, title))}>{CRM.makeDemo}</Button>
							{/if}
							<Button
								variant="quiet"
								icon="pencil"
								onclick={() => {
									activityFor = { id: o.id, title };
									activityOpen = true;
								}}>{CRM.logActivity}</Button
							>
							{#if may('crm_outreach_draft:write')}
							<Button
								variant="quiet"
								icon="pencil"
								onclick={() => {
									replyFor = { id: o.id, title };
									replyOpen = true;
								}}>{CRM.replyAction}</Button
							>
							{/if}
							{#if canCloseDeal(stage) && may('crm_payment:write') && session.currency === 'IRR'}
								<Button
									variant="quiet"
									icon="check"
									onclick={() => {
										closeFor = { id: o.id, title };
										closeOpen = true;
									}}>{CRM.closeDeal}</Button
								>
							{/if}
							{#if may('crm_outreach_draft:write')}
							<Button
								variant="quiet"
								icon="plus"
								onclick={() => {
									draftFor = { id: o.id, title, business: typeof o.data.business === 'string' ? o.data.business : '' };
									draftOpen = true;
								}}>{CRM.draftAction}</Button
							>
							{/if}
							</Write>
						</li>
					{/each}
				</ul>
			</section>
		{/each}
	</div>
		{/snippet}
	</LoadState>
{/if}

<Dialog bind:open={lostOpen} title={CRM.lostTitle}>
	<form id="crm-lost" onsubmit={confirmLost}>
		<TextField id="crm-lost-reason" label={CRM.lostReason} bind:value={lostReason} required />
	</form>
	{#snippet actions()}
		<Button onclick={() => (lostOpen = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-lost" variant="primary" disabled={!lostReason.trim()}>{CRM.save}</Button>
	{/snippet}
</Dialog>

{#if activityFor}
	<ActivityDialog
		bind:open={activityOpen}
		opportunity={activityFor}
		kinds={kindLabels}
		{tz}
		ondone={() => {
			toasts.show(CRM.logged, 'success');
			attempt++;
		}}
	/>
{/if}

{#if replyFor}
	<ReplyDialog
		bind:open={replyOpen}
		opportunity={replyFor}
		ondone={(stopped) => {
			toasts.show(stopped ? CRM.replyStopped : CRM.replyLogged, 'success');
			attempt++;
		}}
	/>
{/if}

{#if closeFor}
	{#key closeFor.id}
		<CloseDialog
			bind:open={closeOpen}
			opportunity={closeFor}
			ondone={() => {
				toasts.show(CRM.closed(closeFor?.title ?? ''), 'success');
				attempt++;
			}}
		/>
	{/key}
{/if}

{#if draftFor}
	{#key draftFor.id}
		<DraftDialog bind:open={draftOpen} opportunity={draftFor} ondone={() => toasts.show(CRM.drafted, 'success')} />
	{/key}
{/if}

<style>
	.note {
		color: var(--color-text-muted);
	}
	.board {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: minmax(15rem, 1fr);
		gap: var(--space-gap-stack);
		overflow-x: auto;
		padding-block-end: 0.5rem;
	}
	/* On a phone the stages stand one under another, so nothing is off to the side. */
	@media (max-width: 40rem) {
		.board {
			grid-auto-flow: row;
			grid-auto-columns: minmax(0, 1fr);
			overflow-x: visible;
		}
	}
	.column {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
		padding: 0.75rem;
		background: var(--color-surface-sunken);
		border-radius: var(--radius-card);
	}
	h2 {
		display: flex;
		justify-content: space-between;
		margin: 0;
		font-size: var(--font-size-md);
	}
	.count {
		color: var(--color-text-muted);
		font-weight: 400;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.5rem;
	}
	.card {
		display: grid;
		gap: 0.35rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.title {
		font-weight: 600;
		color: inherit;
	}
	.link {
		display: grid;
		gap: 0.25rem;
		min-inline-size: 0;
	}
	.link code {
		overflow-wrap: anywhere;
		font-size: var(--font-size-sm);
	}
	.sub {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.35rem;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
