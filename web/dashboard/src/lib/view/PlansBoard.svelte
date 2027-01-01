<script lang="ts">
	import { onDestroy } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import {
		plans as loadPlans,
		purchases as loadPurchases,
		QUOTA,
		refundPurchase,
		savePlan,
		type Plan,
		type PlanInput,
		type Purchase
	} from '$lib/api/plans';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import NumberField from '$lib/components/NumberField.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import Tabs from '$lib/components/Tabs.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import Toggle from '$lib/components/Toggle.svelte';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { GB, MB, PLAN_FIELD_ERRORS, PLANS, quotaLines, toman } from '$lib/messages/plans';
	import { useScreen } from './screenState.svelte';

	/** A whole piece: the heading is the document's (`lib/screens/plans.json`). */
	let {
		listOf = loadPlans,
		boughtOf = loadPurchases,
		save = savePlan,
		refundOf = refundPurchase
	}: { listOf?: typeof loadPlans; boughtOf?: typeof loadPurchases; save?: typeof savePlan; refundOf?: typeof refundPurchase } = $props();

	/** Plans end users buy (#92): the catalogue, and the purchases with hand-recorded refunds. */
	let tab = $state('plans');

	// ------------------------------------------------ catalogue
	let items = $state<Plan[]>([]);
	let loaded = $state(false);
	let loadError = $state('');
	let notice = $state('');

	async function load() {
		loadError = '';
		try {
			items = (await listOf()).items;
			loaded = true;
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	$effect(() => {
		load();
	});

	// The form, in display units (toman, GB, MB).
	let open = $state(false);
	let editing = $state<Plan | null>(null);
	let name = $state('');
	let slug = $state('');
	let text = $state('');
	let price = $state<number | null>(null);
	let days = $state<number | null>(30);
	let storage = $state<number | null>(null);
	let maxFile = $state<number | null>(null);
	let links = $state<number | null>(null);
	let position = $state<number | null>(0);
	let active = $state(true);
	let busy = $state(false);
	let formError = $state('');
	let fieldErrors = $state<Record<string, string>>({});

	function edit(p: Plan | null) {
		editing = p;
		name = p?.name ?? '';
		slug = p?.slug ?? '';
		text = p?.description ?? '';
		price = p ? p.price_rial / 10 : null;
		days = p?.duration_days ?? 30;
		const q = p?.quotas ?? {};
		storage = q[QUOTA.storageBytes] != null ? q[QUOTA.storageBytes] / GB : null;
		maxFile = q[QUOTA.maxFileBytes] != null ? q[QUOTA.maxFileBytes] / MB : null;
		links = q[QUOTA.shareLinks] ?? null;
		position = p?.position ?? 0;
		active = p?.active ?? true;
		formError = '';
		fieldErrors = {};
		open = true;
	}

	function fieldsOf(e: Problem): Record<string, string> {
		const out: Record<string, string> = {};
		for (const [pointer, code] of Object.entries(e.error_codes ?? {})) {
			const key = pointer.split('/')[1] ?? '';
			out[key] = PLAN_FIELD_ERRORS[code] ?? problemMessage(e);
		}
		return out;
	}

	async function submit(ev: SubmitEvent) {
		ev.preventDefault();
		// Unknown quota keys (set by another tool) survive an edit.
		const quotas: Record<string, number> = { ...(editing?.quotas ?? {}) };
		const put = (k: string, v: number | null, unit: number) => {
			if (v == null) delete quotas[k];
			else quotas[k] = Math.round(v * unit);
		};
		put(QUOTA.storageBytes, storage, GB);
		put(QUOTA.maxFileBytes, maxFile, MB);
		put(QUOTA.shareLinks, links, 1);
		const input: PlanInput = {
			...(editing ? { id: editing.id, version: editing.version } : {}),
			slug: slug.trim(),
			name: name.trim(),
			description: text.trim(),
			price_rial: Math.round((price ?? 0) * 10),
			duration_days: Math.trunc(days ?? 0),
			quotas,
			active,
			position: Math.trunc(position ?? 0)
		};
		busy = true;
		formError = '';
		fieldErrors = {};
		try {
			await save(input);
			open = false;
			notice = PLANS.form.saved;
			await load();
		} catch (e) {
			if (e instanceof Problem) {
				fieldErrors = fieldsOf(e);
				formError = fieldErrors[''] ?? problemMessage(e);
			} else formError = NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}

	// ------------------------------------------------ purchases
	let bought = $state<Purchase[]>([]);
	let next = $state<string | null>(null);
	let paidOnly = $state(false);
	let boughtLoaded = $state(false);
	let boughtError = $state('');

	async function loadBought(more = false) {
		boughtError = '';
		try {
			const r = await boughtOf({ paid: paidOnly, before: more ? next : null });
			bought = more ? [...bought, ...r.items] : r.items;
			next = r.next;
			boughtLoaded = true;
		} catch (e) {
			boughtError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	$effect(() => {
		if (tab === 'purchases') loadBought();
	});

	let refunding = $state<Purchase | null>(null);
	let refundOpen = $state(false);
	let refundAmount = $state<number | null>(null);
	let refundNote = $state('');
	let refundError = $state('');

	function startRefund(p: Purchase) {
		refunding = p;
		refundAmount = p.amount_rial / 10;
		refundNote = '';
		refundError = '';
		refundOpen = true;
	}

	async function refund(ev: SubmitEvent) {
		ev.preventDefault();
		if (!refunding) return;
		busy = true;
		refundError = '';
		try {
			const updated = await refundOf(refunding.id, Math.round((refundAmount ?? 0) * 10), refundNote.trim());
			bought = bought.map((b) => (b.id === updated.id ? updated : b));
			refundOpen = false;
			notice = PLANS.purchases.refundDone;
		} catch (e) {
			if (e instanceof Problem) {
				const f = fieldsOf(e);
				refundError = f.amount_rial ?? f[''] ?? problemMessage(e);
			} else refundError = NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}

	const tone = (s: Purchase['status']) =>
		s === 'paid' ? 'success' : s === 'pending' ? 'info' : s === 'refunded' ? 'warning' : 'danger';

	/** Opens the window of a new one: the head's button (a document's `asks: "new"`, the hand page's own). */
	export const startNew = () => edit(null);

	const screen = useScreen();
	const answer = {
		run: startNew,
		busy: false,
		get off() {
			return false;
		}
	};
	screen.answers.set('new', answer);
	// The head's button stood back until there was something to answer it.
	screen.held = false;
	onDestroy(() => {
		if (screen.answers.get('new') === answer) screen.answers.delete('new');
	});
</script>

{#if notice}<p class="notice" role="status">{notice}</p>{/if}

<Tabs
	label={PLANS.title}
	bind:value={tab}
	items={[
		{ value: 'plans', label: PLANS.tabs.plans },
		{ value: 'purchases', label: PLANS.tabs.purchases }
	]}
>
	{#snippet panel(v)}
		{#if v === 'plans'}
			{#if loadError}
				<ErrorPanel message={loadError} onretry={load} />
			{:else if !loaded}
				<Skeleton lines={4} />
			{:else if items.length === 0}
				<div data-testid="empty"><EmptyState title={PLANS.empty} text={PLANS.emptyText} icon="file" /></div>
			{:else}
				<ul class="grid">
					{#each items as p (p.id)}
						<li class="card" aria-labelledby="plan-{p.id}">
							<div class="head">
								<h2 id="plan-{p.id}">{p.name}</h2>
								<Badge tone={p.active ? 'success' : 'neutral'}>{p.active ? PLANS.active : PLANS.archived}</Badge>
							</div>
							<p class="price"><strong>{toman(p.price_rial)}</strong> {PLANS.perDays(p.duration_days)}</p>
							<p class="muted"><Ltr code text={`/plans · ${p.slug}`} /></p>
							{#if p.description}<p>{p.description}</p>{/if}
							{#if Object.keys(p.quotas).length}
								<ul class="quotas">
									{#each quotaLines(p.quotas) as line (line)}<li>{line}</li>{/each}
								</ul>
							{/if}
							<Button onclick={() => edit(p)}>{PLANS.edit}</Button>
						</li>
					{/each}
				</ul>
				<p class="muted"><a href="/plans" target="_blank" rel="noopener">{PLANS.publicLink}</a></p>
			{/if}
		{:else}
			<Toggle id="paid-only" label={PLANS.purchases.paidOnly} bind:checked={paidOnly} onchange={() => loadBought()} />
			{#if boughtError}
				<ErrorPanel message={boughtError} onretry={() => loadBought()} />
			{:else if !boughtLoaded}
				<Skeleton lines={4} />
			{:else if bought.length === 0}
				<div data-testid="no-purchases"><EmptyState title={PLANS.purchases.empty} icon="empty" /></div>
			{:else}
				<ul class="grid">
					{#each bought as b (b.id)}
						<li class="card" aria-labelledby="pur-{b.id}" data-status={b.status}>
							<div class="head" id="pur-{b.id}">
								<Badge tone={tone(b.status)}>{PLANS.status[b.status]}</Badge>
								<span>{b.plan_name}</span>
								{#if b.receipt_no}<span class="muted">{PLANS.purchases.receipt} {b.receipt_no.toLocaleString('fa-IR')}</span>{/if}
							</div>
							<dl>
								<div><dt>{PLANS.purchases.at}</dt><dd>{jalali(b.at)}</dd></div>
								<div><dt>{PLANS.purchases.subject}</dt><dd><Ltr code text={b.subject_id} /></dd></div>
								<div><dt>{PLANS.form.price}</dt><dd>{toman(b.amount_rial)}</dd></div>
								{#if b.ref_number}<div><dt>{PLANS.purchases.refNumber}</dt><dd><Ltr text={b.ref_number} /></dd></div>{/if}
								{#if b.expires_at}<div><dt>{PLANS.purchases.expires}</dt><dd>{jalali(b.expires_at)}</dd></div>{/if}
								{#if b.refund_rial}<div><dt>{PLANS.purchases.refunded}</dt><dd>{toman(b.refund_rial)} · {jalali(b.refunded_at ?? '')}</dd></div>{/if}
							</dl>
							{#if b.status === 'paid'}
								<Button variant="danger" onclick={() => startRefund(b)}>{PLANS.purchases.refund}</Button>
							{/if}
						</li>
					{/each}
				</ul>
				{#if next}<Button onclick={() => loadBought(true)}>{PLANS.purchases.more}</Button>{/if}
			{/if}
		{/if}
	{/snippet}
</Tabs>

<Dialog bind:open title={editing ? PLANS.form.editTitle : PLANS.form.newTitle} description={PLANS.form.description}>
	<form id="plan-form" onsubmit={submit} novalidate>
		<TextField id="plan-name" label={PLANS.form.name} bind:value={name} error={fieldErrors.name} required />
		<TextField id="plan-slug" label={PLANS.form.slug} bind:value={slug} hint={PLANS.form.slugHint} error={fieldErrors.slug} dir="ltr" required />
		<TextField id="plan-text" label={PLANS.form.text} bind:value={text} error={fieldErrors.description} />
		<NumberField id="plan-price" label={PLANS.form.price} bind:value={price} min={1000} error={fieldErrors.price_rial} required />
		<NumberField id="plan-days" label={PLANS.form.duration} bind:value={days} min={1} max={3660} error={fieldErrors.duration_days} required />
		<NumberField id="plan-storage" label={PLANS.form.storage} bind:value={storage} min={0} hint={PLANS.form.quotaHint} error={fieldErrors.quotas} />
		<NumberField id="plan-maxfile" label={PLANS.form.maxFile} bind:value={maxFile} min={0} />
		<NumberField id="plan-links" label={PLANS.form.shareLinks} bind:value={links} min={0} />
		<NumberField id="plan-position" label={PLANS.form.position} bind:value={position} />
		<Toggle id="plan-active" label={PLANS.form.active} bind:checked={active} />
		{#if formError}<p class="error" role="alert">{formError}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{PLANS.form.cancel}</Button>
		<Button type="submit" form="plan-form" variant="primary" loading={busy}>{PLANS.form.save}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={refundOpen} title={PLANS.purchases.refundTitle} description={PLANS.purchases.refundText}>
	<form id="refund-form" onsubmit={refund} novalidate>
		<NumberField id="refund-amount" label={PLANS.purchases.refundAmount} bind:value={refundAmount} min={1} error={refundError || undefined} required />
		<TextField id="refund-note" label={PLANS.purchases.refundNote} bind:value={refundNote} />
	</form>
	{#snippet actions()}
		<Button onclick={() => (refundOpen = false)}>{PLANS.form.cancel}</Button>
		<Button type="submit" form="refund-form" variant="danger" loading={busy}>{PLANS.purchases.refundSave}</Button>
	{/snippet}
</Dialog>

<style>
	.grid {
		list-style: none;
		margin: var(--space-gap-stack) 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		font-weight: 600;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.price {
		margin: 0;
		color: var(--color-text-muted);
	}
	.price strong {
		color: var(--color-text-default);
	}
	p {
		margin: 0;
	}
	.quotas {
		margin: 0;
		padding-inline-start: var(--space-gap-stack);
		font-size: var(--font-size-sm);
	}
	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
		font-size: var(--font-size-sm);
	}
	dl div {
		display: contents;
	}
	dt,
	.muted {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
	}
	form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		color: var(--color-state-success);
	}
</style>
