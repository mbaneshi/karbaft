<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { siteInfo } from '$lib/api/site';
	import { wallet, walletLedger } from '$lib/api/wallet';
	import { jalali } from '$lib/jalali';
	import { USAGE } from '$lib/messages/usage';
	import { problemMessage, rial } from '$lib/messages';
	import type { LedgerEntry, WalletStatus } from '$lib/types';

	let status = $state<WalletStatus | null>(null);
	let entries = $state<LedgerEntry[]>([]);
	let next = $state<number | null>(null);
	let error = $state('');
	let busy = $state(false);
	/** Who sets the prices (S2); neutral until `/v1/site/info` answers. */
	let operator = $state(USAGE.operatorFallback);

	function message(e: unknown): string {
		return e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
	}

	const capabilityLabel = (c: string | null) => (c ? (USAGE.capabilities[c] ?? c) : '');
	const quantity = (n: number | null) => (n === null ? '' : n.toLocaleString('fa-IR'));

	$effect(() => {
		siteInfo()
			.then((info) => (operator = info.operator_name))
			.catch(() => {
				// the hint keeps its neutral wording
			});
		(async () => {
			try {
				const [s, page] = await Promise.all([wallet(), walletLedger()]);
				status = s;
				entries = page.items;
				next = page.next;
			} catch (e) {
				error = message(e);
			}
		})();
	});

	async function more() {
		busy = true;
		try {
			const page = await walletLedger(next);
			entries = [...entries, ...page.items];
			next = page.next;
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

<h1>{USAGE.title}</h1>

{#if error}<p class="error" role="alert">{error}</p>{/if}

{#if status}
	{#if status.mode === 'free'}<p class="notice" role="status">{USAGE.freeMode}</p>{/if}
	<section class="card">
		<dl class="balances">
			<div><dt>{USAGE.balance}</dt><dd data-testid="balance">{rial(status.balance_rial)}</dd></div>
			<div><dt>{USAGE.held}</dt><dd>{rial(status.held_rial)}</dd></div>
			<div><dt>{USAGE.available}</dt><dd>{rial(status.available_rial)}</dd></div>
		</dl>
	</section>

	<section class="card">
		<h2>{USAGE.totalsTitle}</h2>
		{#if status.totals.length === 0}
			<p>{USAGE.empty}</p>
		{:else}
			<table>
				<thead><tr><th>{USAGE.capability}</th><th>{USAGE.spent}</th><th>{USAGE.uses}</th><th>{USAGE.quantity}</th></tr></thead>
				<tbody>
					{#each status.totals as t (t.capability)}
						<tr>
							<td>{capabilityLabel(t.capability)}</td>
							<td>{rial(t.spent_rial)}</td>
							<td>{t.uses.toLocaleString('fa-IR')}</td>
							<td>{quantity(t.quantity)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</section>

	<section class="card">
		<h2>{USAGE.holdsTitle}</h2>
		{#if status.holds.length === 0}
			<p>{USAGE.empty}</p>
		{:else}
			<table>
				<thead><tr><th>{USAGE.capability}</th><th>{USAGE.amount}</th><th>{USAGE.at}</th><th>{USAGE.expires}</th></tr></thead>
				<tbody>
					{#each status.holds as h (h.id)}
						<tr>
							<td>{capabilityLabel(h.capability)}</td>
							<td>{rial(h.amount_rial)}</td>
							<td>{jalali(h.at)}</td>
							<td>{jalali(h.expires_at)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</section>

	<section class="card" aria-labelledby="prices-title">
		<h2 id="prices-title">{USAGE.pricesTitle}</h2>
		<p data-testid="prices-hint">{USAGE.pricesHint(operator)}</p>
		<dl class="balances">
			<div><dt>{USAGE.holdPerCall}</dt><dd>{rial(status.prices.ai_hold_rial)}</dd></div>
			<div><dt>{USAGE.minCharge}</dt><dd>{rial(status.prices.min_charge_rial)}</dd></div>
			<div><dt>{USAGE.markup}</dt><dd>٪{status.prices.ai_markup_percent.toLocaleString('fa-IR')}</dd></div>
		</dl>
		{#if status.prices.ai_models.length > 0}
			<table>
				<thead><tr><th>{USAGE.model}</th><th>{USAGE.per1kIn}</th><th>{USAGE.per1kOut}</th></tr></thead>
				<tbody>
					{#each status.prices.ai_models as m (m.model)}
						<tr><td dir="ltr">{m.model}</td><td>{rial(m.prompt_per_1k_rial)}</td><td>{rial(m.completion_per_1k_rial)}</td></tr>
					{/each}
				</tbody>
			</table>
		{/if}
		{#if status.prices.units.length > 0}
			<table>
				<thead><tr><th>{USAGE.capability}</th><th>{USAGE.unit}</th><th>{USAGE.perUnit}</th></tr></thead>
				<tbody>
					{#each status.prices.units as u (u.capability + u.unit)}
						<tr><td>{capabilityLabel(u.capability)}</td><td>{u.unit}</td><td>{rial(u.rial_per_unit)}</td></tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</section>

	<section class="card">
		<h2>{USAGE.ledgerTitle}</h2>
		{#if entries.length === 0}
			<p>{USAGE.empty}</p>
		{:else}
			<table>
				<thead>
					<tr><th>{USAGE.at}</th><th>{USAGE.kind}</th><th>{USAGE.capability}</th><th>{USAGE.amount}</th><th>{USAGE.quantity}</th><th>{USAGE.note}</th></tr>
				</thead>
				<tbody>
					{#each entries as e (e.id)}
						<tr>
							<td>{jalali(e.at)}</td>
							<td>{USAGE.kinds[e.kind] ?? e.kind}</td>
							<td>{capabilityLabel(e.capability)}</td>
							<td>{rial(e.amount_rial)}</td>
							<td>{quantity(e.quantity)}</td>
							<td>{e.note ?? ''}</td>
						</tr>
					{/each}
				</tbody>
			</table>
			{#if next}<button type="button" onclick={more} disabled={busy}>{USAGE.more}</button>{/if}
		{/if}
	</section>
{/if}

<style>
	.balances {
		display: flex;
		flex-wrap: wrap;
		gap: 2rem;
		margin: 0;
	}
	.balances dd {
		margin: 0.25rem 0 0;
		font-size: var(--font-size-lg);
		font-weight: bold;
	}
</style>
