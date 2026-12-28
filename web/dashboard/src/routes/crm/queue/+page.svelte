<script lang="ts">
	import { tick } from 'svelte';
	import { useReadOnly } from '$lib/readOnly';
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import {
		approveOutreach,
		checkOutreach,
		closedBusinesses,
		markSentOutreach,
		reconcileOutreach,
		rejectOutreach,
		setOutreachSettings,
		type OutreachCheck,
		type OutreachSettings
	} from '$lib/api/crm';
	import { Badge, Button, Checkbox, Dialog, EmptyState, ErrorPanel, Link, NumberField, PageHeader, Skeleton, TextField, toasts } from '$lib/components';
	import { me } from '$lib/api/auth';
	import { jalali } from '$lib/jalali';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { crmInfo, listAll } from '../data';
	import { CRM } from '../messages';
	import { channelLabel, DEFAULT_SETTINGS, newestFirst, refusalMessage, settingsError, isFollowUp, isReferral, settingsPatch, stateLabel, visibleInQueue, waitsForFounder } from './logic';

	/**
	 * The outreach approval queue. Nothing here sends by itself: a draft is
	 * approved by the founder at the version `check` returned, and a row shows
	 * «تأیید» only while `check` says it can be approved. The recipient is
	 * only ever the masked form `check` returns. A manual draft approved before
	 * its business said no shows that instead: no text to copy, no button.
	 */
	interface QueueRow {
		id: string;
		version: number;
		updated_at?: string;
		data: Record<string, unknown>;
		check: OutreachCheck | null;
		checking: boolean;
		notice: string;
		busy: boolean;
		/** Approved, and its business must no longer be contacted. */
		closed: boolean;
	}

	let off = $state(false);
	let failure = $state('');
	let rows = $state<QueueRow[] | null>(null);
	let titles = $state<Record<string, string>>({});
	let attempt = $state(0);
	let perms = $state<string[]>([]);
	const canApprove = $derived(allowed(perms, 'crm_outreach:approve'));
	let reconciled = false;

	let rejectFor = $state<QueueRow | null>(null);
	let rejectOpen = $state(false);
	let rejectReason = $state('');

	let saved = $state<OutreachSettings>({ ...DEFAULT_SETTINGS });
	let form = $state<OutreachSettings>({ ...DEFAULT_SETTINGS });
	let settingsFailure = $state('');
	let settingsLoaded = false;
	let settingsBusy = $state(false);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	/** approve and mark_sent need their own permission; a 403 there says so. */
	const approveMessage = (e: unknown) => (e instanceof Problem && e.status === 403 ? CRM.noApprovePermission : message(e));

	async function load() {
		failure = '';
		try {
			const i = await crmInfo();
			if (!i?.crm_outreach_draft) {
				off = true;
				return;
			}
			// Once per opening: turns queued drafts into sent or failed.
			if (!reconciled) {
				reconciled = true;
				await reconcileOutreach().catch(() => undefined);
			}
			const res = await listAll('crm_outreach_draft');
			titles = res.refTitles;
			// `check` answers for waiting drafts only; an approved one is matched
			// here. If the list cannot be read, no text is shown at all.
			const stopped = new Set<string>();
			if (res.items.some((r) => r.data.state === 'approved')) {
				const [opps, closed] = await Promise.all([listAll('crm_opportunity'), closedBusinesses()]);
				const no = new Set(closed);
				for (const o of opps.items) if (no.has(String(o.data.business))) stopped.add(o.id);
			}
			rows = newestFirst(res.items)
				.filter((r) => visibleInQueue(String(r.data.state)))
				.map((r) => ({
					...r,
					check: null,
					checking: r.data.state === 'draft',
					notice: '',
					busy: false,
					closed: r.data.state === 'approved' && stopped.has(String(r.data.opportunity))
				}));
			void Promise.all(rows.filter((r) => r.data.state === 'draft').map(recheck));
			void loadSettings();
		} catch (e) {
			failure = message(e);
		}
	}

	async function loadSettings() {
		try {
			const res = await listAll('crm_outreach_settings');
			const d = res.items[0]?.data;
			if (d && !settingsLoaded) {
				settingsLoaded = true;
				saved = { ...DEFAULT_SETTINGS, ...(d as Partial<OutreachSettings>) };
				form = { ...saved };
			}
		} catch {
			// The defaults stay; the form still works.
		}
	}

	async function recheck(r: QueueRow) {
		r.checking = true;
		if (r.notice === CRM.checkFailed) r.notice = '';
		try {
			r.check = await checkOutreach(r.id);
			r.version = r.check.version;
			// What the founder reads is what approve would send at this version.
			r.data = { ...r.data, body: r.check.body };
		} catch {
			r.check = null;
			r.notice = CRM.checkFailed;
		} finally {
			r.checking = false;
		}
	}

	$effect(() => {
		me()
			.then((u) => (perms = u.perms))
			.catch(() => (perms = []));
	});

	$effect(() => {
		void attempt;
		void load();
	});

	const waiting = $derived((rows ?? []).filter((r) => waitsForFounder(String(r.data.state))));
	const inFlight = $derived((rows ?? []).filter((r) => !waitsForFounder(String(r.data.state))));

	/** The row's new state: a state the queue does not show removes the row. */
	const leave = (r: QueueRow, state: string) => {
		if (visibleInQueue(state)) r.data = { ...r.data, state };
		else rows = (rows ?? []).filter((x) => x.id !== r.id);
	};

	/**
	 * A decision disables its button and may remove its card, so the focus falls to the page.
	 * It goes back to that card, or to the one now in its place; never to a button, where a
	 * second Enter would decide the next draft.
	 */
	const cards = () => [...document.querySelectorAll<HTMLElement>('li[data-row]')];
	const place = (r: QueueRow) => cards().findIndex((c) => c.dataset.row === r.id);
	async function keepFocus(r: QueueRow, at: number) {
		await tick();
		if (document.activeElement && document.activeElement !== document.body) return;
		const all = cards();
		const card = all.find((c) => c.dataset.row === r.id) ?? all[Math.min(at, all.length - 1)];
		(card ?? document.getElementById('main'))?.focus();
	}

	async function approve(r: QueueRow) {
		if (r.busy || !r.check?.ok) return;
		const at = place(r);
		r.busy = true;
		r.notice = '';
		try {
			const res = await approveOutreach(r.id, r.check.version);
			if ('refused' in res) {
				r.notice = refusalMessage(res.refused);
				if (res.refused === 'wrong_state') {
					attempt++;
				} else {
					await recheck(r);
					// The re-check says the same thing: show it once.
					if (r.check && !r.check.ok && r.check.code && refusalMessage(r.check.code) === r.notice) r.notice = '';
				}
				return;
			}
			leave(r, res.state);
			r.check = null;
			toasts.show(res.state === 'approved' ? CRM.approvedManual : CRM.approvedSent, 'success');
		} catch (e) {
			r.notice = approveMessage(e);
		} finally {
			r.busy = false;
			await keepFocus(r, at);
		}
	}

	async function markSent(r: QueueRow) {
		const at = place(r);
		r.busy = true;
		r.notice = '';
		try {
			const res = await markSentOutreach(r.id);
			if ('refused' in res) {
				if (res.refused === 'do_not_contact') r.closed = true;
				else r.notice = refusalMessage(res.refused);
				return;
			}
			leave(r, res.state);
			toasts.show(CRM.markedSent, 'success');
		} catch (e) {
			r.notice = approveMessage(e);
		} finally {
			r.busy = false;
			await keepFocus(r, at);
		}
	}

	function askReject(r: QueueRow) {
		rejectFor = r;
		rejectReason = '';
		rejectOpen = true;
	}

	async function confirmReject(e: SubmitEvent) {
		e.preventDefault();
		const r = rejectFor;
		if (!r || !rejectReason.trim()) return;
		const at = place(r);
		rejectOpen = false;
		r.busy = true;
		try {
			const res = await rejectOutreach(r.id, rejectReason.trim());
			if ('refused' in res) {
				r.notice = refusalMessage(res.refused);
				return;
			}
			leave(r, res.state);
			toasts.show(CRM.rejected, 'success');
		} catch (err) {
			r.notice = message(err);
		} finally {
			r.busy = false;
			rejectFor = null;
			await keepFocus(r, at);
		}
	}

	async function saveSettings(e: SubmitEvent) {
		e.preventDefault();
		settingsFailure = '';
		form.link_base = form.link_base.trim();
		form.followup_asset_tag = form.followup_asset_tag.trim();
		form.referral_asset_tag = form.referral_asset_tag.trim();
		const invalid = settingsError(form);
		if (invalid) {
			settingsFailure = invalid;
			return;
		}
		const patch = settingsPatch(saved, form);
		if (Object.keys(patch).length === 0) {
			toasts.show(CRM.settingsNothing, 'info');
			return;
		}
		settingsBusy = true;
		try {
			// What the server stored is the new baseline, never the local form.
			const stored = await setOutreachSettings(patch);
			// A refusal is a normal result, not an error: nothing was stored.
			if (typeof stored.refused === 'string') {
				settingsFailure = refusalMessage(stored.refused);
				return;
			}
			saved = { ...DEFAULT_SETTINGS, ...(stored as Partial<OutreachSettings>) };
			form = { ...saved };
			toasts.show(CRM.settingsSaved, 'success');
		} catch (err) {
			settingsFailure = message(err);
		} finally {
			settingsBusy = false;
		}
	}

	const readOnly = useReadOnly();
</script>

<PageHeader title={CRM.queueTitle} description={CRM.queueIntro} />

{#if off}
	<p class="note">{CRM.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !rows}
	<Skeleton lines={6} />
{:else}
	{#if rows.length === 0}
		<EmptyState title={CRM.queueEmpty} text={readOnly() ? undefined : CRM.queueEmptyText} icon="list-checks" />
	{/if}

	{#snippet card(r: QueueRow)}
		{@const state = String(r.data.state)}
		{@const opp = titles[String(r.data.opportunity)] ?? ''}
		<li class="card" data-testid={waitsForFounder(state) ? 'draft' : 'in-flight'} data-row={r.id} tabindex="-1">
			<div class="head">
				<Badge tone={state === 'failed' ? 'danger' : 'neutral'}>{stateLabel(state)}</Badge>
				{#if isFollowUp(r.data.reason)}<Badge tone="info">{CRM.followupBadge}</Badge>{/if}
				{#if isReferral(r.data.reason)}<Badge tone="info">{CRM.referralBadge}</Badge>{/if}
				<span class="sub">{channelLabel(String(r.data.channel))}</span>
				<code dir="ltr" class="tag">{String(r.data.asset_tag ?? '')}</code>
				{#if r.updated_at}<span class="sub">{jalali(r.updated_at)}</span>{/if}
			</div>
			{#if !r.closed}<p class="body">{String(r.data.body ?? '')}</p>{/if}
			{#if opp}<p class="sub">{CRM.whyText(opp)}</p>{/if}
			{#if state === 'draft' && r.check?.site}
				<p class="sub">{CRM.openSiteFirst}: <Link href={r.check.site} external>{CRM.openSite}</Link></p>
			{/if}
			{#if r.check?.recipient_masked}
				<p class="sub">{CRM.recipient}: <bdi dir="ltr" class="masked">{r.check.recipient_masked}</bdi></p>
			{:else if r.data.channel === 'manual'}
				<p class="sub">{CRM.recipient}: {CRM.recipientManual}</p>
			{/if}
			{#if r.closed}
				<p class="reason" role="status">{CRM.notOk} {refusalMessage('do_not_contact')}</p>
			{:else if r.checking}
				<p class="sub">{CRM.rowChecking}</p>
			{:else if state === 'draft' && r.check && !r.check.ok && r.check.code}
				<p class="reason" role="status">{CRM.notOk} {refusalMessage(r.check.code)}</p>
			{/if}
			{#if r.notice}<p class="reason" role="alert">{r.notice}</p>{/if}
			{#if waitsForFounder(state) && !r.closed}
				<p class="sub">{CRM.quietNote}</p>
				{#if r.data.channel !== 'manual'}<p class="sub">{CRM.queuedNote}</p>{/if}
				{#if !canApprove}<p class="sub">{CRM.noApprovePermission}</p>{/if}
				<Write><div class="actions">
					{#if canApprove && state === 'draft' && r.check?.ok}
						<Button variant="primary" loading={r.busy} aria-label={CRM.rowLabel(r.data.channel === 'manual' ? CRM.approve : CRM.approveSend, String(r.data.asset_tag ?? ''), String(r.data.body ?? ''))} onclick={() => void approve(r)}>
							{r.data.channel === 'manual' ? CRM.approve : CRM.approveSend}
						</Button>
					{/if}
					{#if canApprove && state === 'approved'}
						<Button variant="primary" loading={r.busy} aria-label={CRM.rowLabel(CRM.markSent, String(r.data.asset_tag ?? ''), String(r.data.body ?? ''))} onclick={() => void markSent(r)}>{CRM.markSent}</Button>
					{/if}
					{#if state === 'draft'}
						<Button disabled={r.busy} aria-label={CRM.rowLabel(CRM.reject, String(r.data.asset_tag ?? ''), String(r.data.body ?? ''))} onclick={() => askReject(r)}>{CRM.reject}</Button>
					{/if}
				</div></Write>
			{/if}
		</li>
	{/snippet}

	{#if waiting.length}
		<h2>{CRM.queueWaiting}</h2>
		<ul class="list">
			{#each waiting as r (r.id)}{@render card(r)}{/each}
		</ul>
	{/if}
	{#if inFlight.length}
		<h2>{CRM.queueSending}</h2>
		<ul class="list">
			{#each inFlight as r (r.id)}{@render card(r)}{/each}
		</ul>
	{/if}

	<details class="settings">
		<summary>{CRM.settingsTitle}</summary>
		<Write frozen><form class="form" onsubmit={saveSettings}>
			<TextField id="out-link-base" label={CRM.linkBase} bind:value={form.link_base} dir="ltr" />
			<NumberField id="out-cap" label={CRM.dailyCap} min={1} max={1000} bind:value={form.daily_cap as number | null} />
			<NumberField id="out-qf" label={CRM.quietFrom} min={0} max={23} bind:value={form.quiet_from_hour as number | null} />
			<NumberField id="out-qt" label={CRM.quietTo} min={0} max={23} bind:value={form.quiet_to_hour as number | null} />
			<TextField id="out-tz" label={CRM.timezone} hint={CRM.timezoneHint} bind:value={form.timezone} dir="ltr" />
			<NumberField id="out-recontact" label={CRM.recontactDays} min={0} max={365} bind:value={form.recontact_days as number | null} />
			<TextField id="out-optout" label={CRM.optoutLine} bind:value={form.optout_line} />
			<Checkbox id="out-pulse" label={CRM.pulseEnabled} bind:checked={form.pulse_enabled} />
			<p class="warning">{CRM.pulseHint}</p>
			<TextField id="out-followup-tag" label={CRM.followupTag} bind:value={form.followup_asset_tag} dir="ltr" />
			<NumberField id="out-max-followups" label={CRM.maxFollowups} min={0} max={10} bind:value={form.max_followups as number | null} />
			<NumberField id="out-stale-days" label={CRM.staleDays} min={1} max={365} bind:value={form.stale_days as number | null} />
			<TextField id="out-referral-tag" label={CRM.referralTag} hint={CRM.referralTagHint} bind:value={form.referral_asset_tag} dir="ltr" />
			<NumberField id="out-referral-days" label={CRM.referralAfterDays} min={1} max={365} bind:value={form.referral_after_days as number | null} />
			<Checkbox id="out-cold" label={CRM.coldSms} bind:checked={form.cold_sms_enabled} />
			<p class="warning">{CRM.coldSmsWarning}</p>
			{#if settingsFailure}<p class="reason" role="alert" data-testid="settings-error">{settingsFailure}</p>{/if}
			<div class="actions"><Button type="submit" variant="primary" loading={settingsBusy}>{CRM.settingsSave}</Button></div>
		</form></Write>
	</details>
{/if}

<Dialog bind:open={rejectOpen} title={CRM.rejectTitle}>
	<form id="crm-reject" onsubmit={confirmReject}>
		<TextField id="crm-reject-reason" label={CRM.rejectReason} bind:value={rejectReason} maxlength={300} required />
	</form>
	{#snippet actions()}
		<Button onclick={() => (rejectOpen = false)}>{CRM.cancel}</Button>
		<Button type="submit" form="crm-reject" variant="primary" disabled={!rejectReason.trim()}>{CRM.reject}</Button>
	{/snippet}
</Dialog>

<style>
	.note {
		color: var(--color-text-muted);
	}
	h2 {
		font-size: var(--font-size-md);
		margin-block: var(--space-gap-stack) 0.5rem;
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.75rem;
	}
	.card {
		display: grid;
		gap: 0.5rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.head,
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}
	/* A state's words are long in Latin script: the badge takes two lines on a phone. */
	.head :global(.badge) {
		white-space: normal;
	}
	.card:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.body {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.sub {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.tag {
		font-size: var(--font-size-sm);
	}
	.reason {
		margin: 0;
		color: var(--color-state-danger);
	}
	.settings {
		margin-block-start: var(--space-gap-stack);
	}
	.settings summary {
		cursor: pointer;
		font-weight: 600;
	}
	.form {
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: 32rem;
		margin-block-start: 0.75rem;
	}
	.warning {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
