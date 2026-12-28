<script lang="ts">
	import { tick } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { changeset as changesetView } from '$lib/api/agent';
	import { approveOutreach, checkOutreach, type OutreachCheck } from '$lib/api/crm';
	import { inbox, type InboxView } from '$lib/api/inbox';
	import { modules } from '$lib/api/modules';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { Badge, Button, EmptyState, Link, LoadState, Ltr, PageHeader, toasts } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { AGENT } from '$lib/messages/agent';
	import type { ChangesetView } from '$lib/types';
	import { CRM } from '../crm/messages';
	import { refusalMessage } from '../crm/queue/logic';
	import {
		askedBy,
		askedByName,
		blockedReason,
		buttonLabels,
		canApprove,
		countLabel,
		decide,
		detailLines,
		flags,
		hasOwnScreen, heldCode,
		isProactive,
		isRefusal,
		offNames,
		previewOf,
		showEmpty,
		sourceLabel,
		type InboxItem
	} from './logic';
	import { INBOX } from './messages';
	import PlainText from './PlainText.svelte';
	import PlainValue from './PlainValue.svelte';
	import Preview from './Preview.svelte';

	/**
	 * Everything waiting for this person's decision, from every source. A card
	 * is approved here only when it shows all of what the approval does, else
	 * it is opened on its own screen:
	 * - a proposal shows its command and input (`canApprove`);
	 * - a message draft shows what the CRM's own check returns: the masked
	 *   recipient and the exact text, and it is approved at that version;
	 * - a page change shows the same card its own screen shows, with the
	 *   changes and the preview link.
	 * The summary and the details can be model or visitor text, so they are
	 * rendered as plain text only.
	 */
	let view = $state<InboxView | null>(null);
	let failure = $state('');
	let refreshFailed = $state(false);
	let attempt = $state(0);
	let busy = $state<Record<string, boolean>>({});
	/** A refusal: its line, and the item's own screen when it has one. */
	type Notice = { text: string; href: string | null };
	let notices = $state<Record<string, Notice>>({});
	/** A refusal whose item is no longer listed. */
	let gone = $state<Notice | null>(null);

	/** The field labels of each record type, for a proposal's preview; read once, when a preview needs them. */
	let labels = $state<Record<string, Record<string, string>>>({});
	/** Each record type's own label and the field its title is in. */
	let kinds = $state<Record<string, { label: string; titleField: string }>>({});
	let labelsAsked = false;
	/** Modules that are off, and their record types. */
	let off = $state<Set<string>>(new Set());

	async function loadLabels() {
		if (labelsAsked) return;
		labelsAsked = true;
		try {
			const out: Record<string, Record<string, string>> = {};
			const types: Record<string, { label: string; titleField: string }> = {};
			const mods = await modules();
			off = offNames(mods);
			for (const m of mods) {
				for (const e of m.entities) {
					types[e.type] = { label: e.label, titleField: e.title_field };
					const byField: Record<string, string> = {};
					for (const [field, s] of Object.entries(e.schema?.properties ?? {})) {
						const label = (s as Record<string, unknown>)['x-label'];
						if (typeof label === 'string') byField[field] = label;
					}
					out[e.type] = byField;
				}
			}
			labels = out;
			kinds = types;
		} catch {
			// Without labels the preview shows the fields' own names.
		}
	}

	const key = (i: InboxItem) => `${i.source}:${i.id}`;
	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	/** What a draft's own check says, and a page change's own view; a card without one is opened on its screen. */
	let checks = $state<Record<string, OutreachCheck>>({});
	let sets = $state<Record<string, ChangesetView>>({});
	let enriching = 0;

	async function enrich(items: InboxItem[]) {
		const mine = ++enriching;
		const nextChecks: Record<string, OutreachCheck> = {};
		const nextSets: Record<string, ChangesetView> = {};
		await Promise.all(
			items.map(async (i) => {
				try {
					if (i.source === 'crm_outreach_draft') nextChecks[key(i)] = await checkOutreach(i.id);
					else if (i.source === 'changeset' && i.approve && !flags(i).includes('stale')) nextSets[key(i)] = await changesetView(i.id);
				} catch {
					// No check or no view: the card keeps its link to its own screen.
				}
			})
		);
		// A newer list has been asked for since: its answer wins.
		if (mine !== enriching) return;
		checks = nextChecks;
		sets = nextSets;
	}

	async function load() {
		try {
			view = await inbox();
			failure = '';
			refreshFailed = false;
			if (view.items.some((i) => previewOf(i).kind !== 'none')) void loadLabels();
			// Not awaited: the list and its buttons do not wait for the slowest check.
			void enrich(view.items);
		} catch (e) {
			if (view) refreshFailed = true;
			else failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	/** A link to one card: the list arrives after the page, so the browser cannot find it itself. */
	let shown = false;
	$effect(() => {
		if (!view || shown || !location.hash.startsWith('#item-')) return;
		shown = true;
		void tick().then(() => document.getElementById(location.hash.slice(1))?.scrollIntoView());
	});

	/** One decision on a card: runs it, reloads the list, and puts a refusal on the card (or on the page when the card is gone). */
	async function settle(i: InboxItem, run: () => Promise<Notice | null>) {
		const k = key(i);
		if (busy[k]) return;
		const at = position(k);
		busy[k] = true;
		delete notices[k];
		gone = null;
		let notice: Notice | null = null;
		try {
			notice = await run();
		} catch (e) {
			notice = { text: message(e), href: null };
		}
		await load();
		if (notice) {
			if (view?.items.some((x) => key(x) === k)) notices[k] = notice;
			else gone = notice;
		}
		busy[k] = false;
		await keepFocus(k, at);
	}

	let list = $state<HTMLUListElement>();
	const position = (k: string) => view?.items.findIndex((x) => key(x) === k) ?? 0;

	/**
	 * A decision disables its button and often removes its card, so the focus falls to the
	 * page. It goes back to that card, or to the one now in its place; never to a button,
	 * where a second Enter would decide the next item.
	 */
	async function keepFocus(k: string, at: number) {
		await tick();
		if (document.activeElement && document.activeElement !== document.body) return;
		const same = view?.items.findIndex((x) => key(x) === k) ?? -1;
		const cards = list?.isConnected ? list.querySelectorAll<HTMLElement>(':scope > li') : [];
		const card = cards[same >= 0 ? same : Math.min(at, cards.length - 1)];
		(card ?? document.getElementById('main'))?.focus();
	}

	const act = (i: InboxItem, approve: boolean) =>
		settle(i, async () => {
			try {
				return isRefusal(await decide(i, approve)) ? { text: INBOX.notDoneHere, href: hasOwnScreen(i) ? i.href : null } : null;
			} catch (e) {
				// A follow-up card checks its case again at the tap: a refusal means nothing left.
				if (approve && isProactive(i) && e instanceof Problem && e.status < 500) return { text: INBOX.notSent, href: null };
				throw e;
			}
		});

	/** A draft is approved at the version its check read, so the text sent is the text shown. */
	const approveDraft = (i: InboxItem, check: OutreachCheck) =>
		settle(i, async () => {
			const res = await approveOutreach(i.id, check.version);
			if ('refused' in res) return { text: refusalMessage(res.refused), href: i.href };
			toasts.show(res.state === 'approved' ? CRM.approvedManual : CRM.approvedSent, 'success');
			return null;
		});

	async function pageChangeDecided(i: InboxItem, status: string) {
		const at = position(key(i));
		if (status === 'approved') toasts.show(AGENT.published, 'success');
		await load();
		await keepFocus(key(i), at);
	}

	const staleNote = problemMessage(new Problem({ status: 409, title: '', detail: '', code: 'changeset.stale' }));
	const count = $derived(view?.items.length ?? 0);
	const title = $derived(count > 0 ? `${INBOX.title} (${countLabel(count)})` : INBOX.title);
</script>

<PageHeader {title} description={INBOX.intro} />

<LoadState value={view} error={view ? '' : failure} onretry={() => void attempt++} isEmpty={() => false} lines={6}>
	{#snippet children(view)}
	{#if refreshFailed}<p class="quiet" role="status" data-testid="refresh-failed">{INBOX.refreshFailed}</p>{/if}
	{#if view.failed.length}<p class="quiet" data-testid="partial">{INBOX.partial}</p>{/if}
	<div role="alert" data-testid="gone">
		{#if gone}<p class="reason">{gone.text}{#if gone.href} <Link href={gone.href}>{INBOX.review}</Link>{/if}</p>{/if}
	</div>
	{#if showEmpty(view)}
		<EmptyState title={INBOX.empty} text={INBOX.emptyText} icon="check-circle" />
	{:else if view.items.length}
		<ul class="list" bind:this={list}>
			{#each view.items as i, n (key(i))}
				{@const k = key(i)}
				{@const summaryId = `inbox-summary-${n}`}
				{@const label = sourceLabel(i.source)}
				{@const preview = previewOf(i)}
				{@const check = checks[k]}
				{@const set = sets[k]}
				{@const words = buttonLabels(i)}
				{@const blocked = blockedReason(i, off)}
				{@const asker = askedBy(i)}
				{@const person = askedByName(i)}
				<li class="card" data-testid="inbox-item" id="item-{i.source}-{i.id}" tabindex="-1">
					<!-- The card's heading: what kind of decision this is. A page change's own card has headings one level below. -->
					<h2 class="head">
						<Badge tone="neutral">{sourceLabel(i.source)}</Badge>
						{#if flags(i).includes('untrusted')}<Badge tone="warning">{INBOX.untrusted}</Badge>{/if}
						{#if flags(i).includes('stale')}<Badge tone="warning">{INBOX.stale}</Badge>{/if}
					</h2>
					{#if set}
						<ChangesetCard changeset={set} ondecided={(status) => void pageChangeDecided(i, status)} />
					{:else}
						{#if i.source === 'proposal'}
							<p class="summary" id={summaryId} dir="auto"><PlainText text={i.summary} /></p>
						{:else}
							<p class="summary" id={summaryId} dir="auto">{check ? check.body : i.summary}</p>
						{/if}
						{#if asker || person}
							<p class="detail" data-testid="asked-by">
								<span class="sub">{INBOX.askedBy}:</span>
								{asker}{#if person}{asker ? INBOX.listSep : ''}<bdi>{person}</bdi>{/if}
							</p>
						{/if}
						{#if check}
							<p class="detail">
								<span class="sub">{CRM.recipient}:</span>
								{#if check.recipient_masked}<Ltr text={check.recipient_masked} />{:else}<span>{CRM.recipientManual}</span>{/if}
							</p>
							{#if check.site}
								<p class="detail">
									<span class="sub">{CRM.openSiteFirst}:</span>
									<Link href={check.site} external>{CRM.openSite}</Link>
								</p>
							{/if}
						{/if}
						{#each detailLines(i) as line (line.label)}
							<p class="detail">
								<span class="sub">{line.label}:</span>
								{#if line.value !== undefined}<PlainValue value={line.value} />{:else if line.code}<Ltr code text={line.text} />{:else}<span
										dir="auto">{line.text}</span
									>{/if}
							</p>
						{/each}
						{#if preview.kind === 'changes'}
							{@const kind = kinds[preview.type]}
							{@const titleOf = kind ? preview.record[kind.titleField] : undefined}
							<Preview
								changes={preview.changes}
								labels={labels[preview.type] ?? {}}
								kind={kind?.label ?? ''}
								title={typeof titleOf === 'string' ? titleOf : ''}
								id={preview.id}
								deleting={preview.verb === 'delete'}
								comparable={preview.comparable}
							/>
						{:else if preview.kind === 'unavailable'}
							<p class="sub" data-testid="preview-unavailable">{INBOX.previewUnavailable}</p>
						{/if}
						{@const held = heldCode(i)}
						{#if held}<p class="reason" data-testid="held">{INBOX.held} {INBOX.heldWhy[held]}</p>{/if}
						{#if check && !check.ok}<p class="reason" data-testid="would-refuse">{check.code ? refusalMessage(check.code) : INBOX.notDoneHere}</p>{/if}
						{#if flags(i).includes('stale')}<p class="sub">{staleNote}</p>{/if}
					{/if}
					<p class="sub">
						{INBOX.filed}: {jalali(i.created_at)}
						{#if i.expires_at}· {INBOX.expires}: {jalali(i.expires_at)}{/if}
					</p>
					{#if notices[k]}
						<p class="reason" role="alert">
							{notices[k].text}{#if notices[k].href} <Link href={notices[k].href}>{INBOX.review}</Link>{/if}
						</p>
					{/if}
					{#if blocked && canApprove(i)}<p class="reason" id="{summaryId}-blocked" data-testid="blocked">{INBOX.blocked[blocked]}</p>{/if}
					{#if !set}
					<div class="actions">
						{#if canApprove(i)}
							<Button
								variant="primary"
								disabled={busy[k] || !!blocked}
								aria-label={INBOX.actionLabel(words.approve, label)}
								aria-describedby={blocked ? `${summaryId}-blocked` : summaryId}
								onclick={() => void act(i, true)}>{words.approve}</Button
							>
						{:else if i.approve && check?.ok}
							<Button
								variant="primary"
								disabled={busy[k]}
								aria-label={INBOX.actionLabel(INBOX.approve, label)}
								aria-describedby={summaryId}
								onclick={() => void approveDraft(i, check)}>{INBOX.approve}</Button
							>
						{:else if hasOwnScreen(i)}
							<a
								class="primary-link"
								href={i.href}
								aria-label={INBOX.actionLabel(INBOX.review, label)}
								aria-describedby={summaryId}>{INBOX.review}</a
							>
						{/if}
						{#if i.reject}
							<Button
								disabled={busy[k]}
								aria-label={INBOX.actionLabel(words.reject, label)}
								aria-describedby={summaryId}
								onclick={() => void act(i, false)}>{words.reject}</Button
							>
						{/if}
						{#if (canApprove(i) || (i.approve && check?.ok)) && hasOwnScreen(i)}
							<Link href={i.href} aria-label={INBOX.actionLabel(INBOX.review, label)} aria-describedby={summaryId}>{INBOX.review}</Link>
						{/if}
					</div>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{/snippet}
</LoadState>

<style>
	.primary-link {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-block-size: var(--size-touch);
		min-inline-size: var(--size-touch);
		padding-inline: 1rem;
		border-radius: var(--radius-control);
		border: 1px solid transparent;
		font-size: var(--font-size-md);
		line-height: 1.2;
		background: var(--color-surface-inverse);
		color: var(--color-text-on-inverse);
		text-decoration: none;
		transition: background var(--motion-fast);
	}
	.primary-link:hover {
		background: color-mix(in srgb, var(--color-surface-inverse) 88%, var(--color-text-default));
	}
	.primary-link:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.quiet,
	.sub {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.75rem;
	}
	/* A page change's own card sits inside the list's card: one frame, not two. */
	.card :global(.changeset) {
		padding: 0;
		margin: 0;
		border: 0;
		background: none;
	}
	.card {
		display: grid;
		gap: 0.5rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.card:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.head {
		margin: 0;
		font: inherit;
	}
	.head,
	.actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}
	.summary {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.reason {
		margin: 0;
		color: var(--color-state-danger);
	}
	.detail {
		margin: 0;
		overflow-wrap: anywhere;
	}
</style>
