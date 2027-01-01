<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import type { Row } from '$lib/api/daftar';
	import { aiInvocations, type AiInvocation } from '$lib/api/aiUsage';
	import { siteInfo } from '$lib/api/site';
	import { typedOperator } from '$lib/operatorName';
	import { wallet, walletLedger } from '$lib/api/wallet';
	import { EmptyState, ErrorPanel, Ltr, Skeleton } from '$lib/components';
	import { DataTable, StatCard, type TableColumn, type TableQuery } from '$lib/components/data';
	import { localPage } from '$lib/components/patterns';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import type { TableData } from '$lib/components/patterns/ReportPanel.data';
	import { faDigits } from '$lib/components/digits';
	import { LATIN } from '$lib/i18n';
	import { USAGE } from '$lib/messages/usage';
	import { problemMessage, rial } from '$lib/messages';
	import type { LedgerEntry, WalletStatus } from '$lib/types';

	/**
	 * Wallet balance, spend per capability, open holds, the operator's prices and the ledger, on kit components.
	 *
	 * A whole piece: the heading is the document's (`lib/screens/usage.json`).
	 */
	let {
		info = siteInfo,
		invocations = aiInvocations,
		money = wallet,
		ledger = walletLedger
	}: { info?: typeof siteInfo; invocations?: typeof aiInvocations; money?: typeof wallet; ledger?: typeof walletLedger } = $props();
	let status = $state<WalletStatus | null>(null);
	let error = $state('');
	let attempt = $state(0);
	/** Who sets the prices (S2); neutral until `/v1/site/info` answers. */
	let operator = $state(USAGE.operatorFallback);

	function message(e: unknown): string {
		return e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
	}

	let calls = $state<AiInvocation[]>([]);
	let callsError = $state('');

	function capabilityLabel(c: string | null): string {
		if (!c) return '—';
		if (!c.startsWith('feature:')) return USAGE.capabilities[c] ?? c;
		const key = c.slice('feature:'.length);
		const id = key.startsWith('module:') ? key.slice('module:'.length) : key.split('.')[0];
		return USAGE.features[id] ?? USAGE.otherFeature;
	}
	/** A feature is bought for a period: its row says which. */
	function bought(e: LedgerEntry): string {
		const name = capabilityLabel(e.capability);
		const period = e.capability?.startsWith('feature:') && e.unit ? USAGE.units[e.unit] : undefined;
		return period ? `${name} (${period})` : name;
	}
	const quantity = (n: number | null) => (n === null ? null : n);

	$effect(() => {
		void attempt;
		error = '';
		info()
			.then((i) => (operator = typedOperator(i.operator_name) || USAGE.operatorFallback))
			.catch(() => {
				// the hint keeps its neutral wording
			});
		callsError = '';
		invocations().then(
			(r) => (calls = r.items),
			(e) => (callsError = message(e))
		);
		money().then(
			(s) => (status = s),
			(e) => (error = message(e))
		);
	});

	type Cells = Record<string, unknown>;
	const toRows = (items: Cells[], key: string): Row[] =>
		items.map((it, i) => ({
			key: String(it[key] ?? i),
			version: null,
			cells: Object.fromEntries(Object.entries(it).map(([k, v]) => [k, { state: 'value' as const, value: v }]))
		}));
	const local = (rows: Row[]) => async (q: TableQuery) => localPage(rows, q);

	const col = (key: string, label: string, kind: TableColumn['kind'] = 'text'): TableColumn => ({ key, label, kind });

	const holdsCols = [col('capability', USAGE.capability), col('amount', USAGE.amount), col('at', USAGE.at, 'datetime'), col('expires', USAGE.expires, 'datetime')];
	const ledgerCols = [
		col('at', USAGE.at, 'datetime'),
		col('kind', USAGE.kind),
		col('capability', USAGE.capability),
		col('amount', USAGE.amount),
		col('quantity', USAGE.quantity, 'integer'),
		col('note', USAGE.note)
	];

	const callsCols = [
		col('status', USAGE.aiStatus),
		col('model', USAGE.aiModel),
		col('tokens', USAGE.aiTokens),
		col('estimated', USAGE.aiEstimated),
		col('charge', USAGE.aiCharge),
		col('at', USAGE.at, 'datetime')
	];
	const tok = (n: number | null) => (n === null ? '—' : n.toLocaleString('fa-IR'));
	const aiStatus = (c: AiInvocation) =>
		c.status === 'error'
			? `${USAGE.aiStatuses.error}: ${USAGE.aiErrors[c.error_category ?? 'other'] ?? USAGE.aiErrors.other}`
			: (USAGE.aiStatuses[c.status] ?? c.status);
	// Explicit fields only: nothing else on an item can reach the screen.
	const callRows = $derived(
		toRows(
			calls.map((c) => ({
				id: c.id,
				status: aiStatus(c),
				model: c.model,
				tokens: `${tok(c.prompt_tokens)} / ${tok(c.completion_tokens)}`,
				estimated: c.estimated_cost_rial === null ? null : rial(c.estimated_cost_rial),
				charge: c.customer_charge_rial === null ? null : rial(c.customer_charge_rial),
				at: c.at
			})),
			'id'
		)
	);

	/** One row per capability: a few by nature. The holds are up to a hundred, so they keep the table with pages. */
	const totals = $derived<TableData>({
		shape: 'table',
		keyLabel: USAGE.capability,
		measures: [
			{ key: 'spent', label: USAGE.spent, format: 'rial' },
			{ key: 'uses', label: USAGE.uses },
			{ key: 'quantity', label: USAGE.quantity }
		],
		rows: (status?.totals ?? []).map((t) => ({ key: t.capability, label: capabilityLabel(t.capability), values: { spent: t.spent_rial, uses: t.uses, quantity: t.quantity } }))
	});
	const holds = $derived(
		toRows(
			(status?.holds ?? []).map((h) => ({ id: h.id, capability: capabilityLabel(h.capability), amount: rial(h.amount_rial), at: h.at, expires: h.expires_at })),
			'id'
		)
	);
	const ledgerRow = (e: LedgerEntry): Cells => ({
		id: e.id,
		at: e.at,
		kind: USAGE.kinds[e.kind] ?? e.kind,
		capability: bought(e),
		amount: rial(e.amount_rial),
		quantity: quantity(e.quantity),
		note: e.note
	});
	async function loadLedger(q: TableQuery) {
		try {
			const page = await ledger(q.after ? Number(q.after) : null);
			return { rows: toRows(page.items.map(ledgerRow), 'id'), next: page.next === null ? null : String(page.next) };
		} catch (e) {
			throw new Error(message(e));
		}
	}
</script>

{#if error}
	<ErrorPanel message={error} onretry={() => void attempt++} />
{:else if !status}
	<Skeleton lines={6} />
{:else}
	{#if status.mode === 'free'}<p class="notice" role="status">{USAGE.freeMode}</p>{/if}
	<div class="stats" data-cards>
		<div data-testid="balance"><StatCard label={USAGE.balance} value={status.balance_rial} format="rial" compare={false} /></div>
		<StatCard label={USAGE.held} value={status.held_rial} format="rial" compare={false} />
		<StatCard label={USAGE.available} value={status.available_rial} format="rial" compare={false} />
	</div>

	<div class="part"><ReportPanel title={USAGE.totalsTitle} data={totals} emptyTitle={USAGE.empty} /></div>

	<section aria-labelledby="usage-holds">
		<h2 id="usage-holds">{USAGE.holdsTitle}</h2>
		{#if holds.length === 0}
			<p class="none">{USAGE.empty}</p>
		{:else}
			<DataTable label={USAGE.holdsTitle} columns={holdsCols} load={local(holds)} tools={false} />
		{/if}
	</section>

	<section class="card" aria-labelledby="prices-title">
		<h2 id="prices-title">{USAGE.pricesTitle}</h2>
		<p class="hint" data-testid="prices-hint">{USAGE.pricesHint(operator)}</p>
		<dl class="prices">
			<div><dt>{USAGE.holdPerCall}</dt><dd>{rial(status.prices.ai_hold_rial)}</dd></div>
			<div><dt>{USAGE.minCharge}</dt><dd>{rial(status.prices.min_charge_rial)}</dd></div>
			<div><dt>{USAGE.markup}</dt><dd>{LATIN ? `${status.prices.ai_markup_percent}%` : `٪${faDigits(status.prices.ai_markup_percent)}`}</dd></div>
		</dl>
		{#if status.prices.ai_models.length > 0}
			<ul class="models">
				{#each status.prices.ai_models as m (m.model)}
					<li>
						<span class="model">{USAGE.model}: <Ltr code text={m.model} /></span>
						<span>{USAGE.per1kIn}: {rial(m.prompt_per_1k_rial)}</span>
						<span>{USAGE.per1kOut}: {rial(m.completion_per_1k_rial)}</span>
					</li>
				{/each}
			</ul>
		{/if}
		{#if status.prices.units.length > 0}
			<ul class="models">
				{#each status.prices.units as u (u.capability + u.unit)}
					<li>
						<span class="model">{capabilityLabel(u.capability)}</span>
						<span>{USAGE.unit}: {#if USAGE.units[u.unit]}{USAGE.units[u.unit]}{:else}<Ltr text={u.unit} />{/if}</span>
						<span>{USAGE.perUnit}: {rial(u.rial_per_unit)}</span>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	<section aria-labelledby="usage-ai-calls">
		<h2 id="usage-ai-calls">{USAGE.aiCallsTitle}</h2>
		{#if callsError}
			<p class="error" role="alert">{callsError}</p>
		{:else if callRows.length === 0}
			<EmptyState title={USAGE.empty} icon="meter" />
		{:else}
			<DataTable label={USAGE.aiCallsTitle} columns={callsCols} load={local(callRows)} pageSize={50} tools={false} />
		{/if}
	</section>

	<section aria-labelledby="usage-ledger">
		<h2 id="usage-ledger">{USAGE.ledgerTitle}</h2>
		<DataTable label={USAGE.ledgerTitle} columns={ledgerCols} load={loadLedger} pageSize={50} tools={false}>
			{#snippet empty()}<EmptyState title={USAGE.empty} icon="table" />{/snippet}
		</DataTable>
	</section>
{/if}

<style>
	.stats {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 13rem), 1fr));
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-section);
	}
	section,
	.part {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-lg);
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.none {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.hint {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
	.prices {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack) var(--space-gap-section);
		margin: 0 0 var(--space-gap-stack);
	}
	.prices dt {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.prices dd {
		margin: 0.25rem 0 0;
		font-size: var(--font-size-lg);
		font-weight: 700;
	}
	.models {
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	.models li {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem var(--space-gap-stack);
		padding-block: 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	.model {
		font-weight: 600;
	}
	.error {
		color: var(--color-state-danger);
	}
	.notice {
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-info);
		border-radius: var(--radius-card);
	}
</style>
