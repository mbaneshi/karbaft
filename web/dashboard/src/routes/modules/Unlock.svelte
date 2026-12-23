<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { runCommand } from '$lib/api/commands';
	import { wallet } from '$lib/api/wallet';
	import { Button, Dialog } from '$lib/components';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { MODULES } from '$lib/messages/modules';
	import type { ModuleInfo } from '$lib/types';

	/** The unlock sheet of a locked feature: what it does, what it takes, and one action. */
	let { module, reload }: { module: ModuleInfo; reload: () => void } = $props();

	let open = $state(false);
	let offer = $state<{ rial: number; days: number } | null>(null);
	let available = $state(0);
	let error = $state('');
	let busy = $state(false);
	/** The sheet shows a price: only for someone who may pay it. Unknown counts as no. */
	let maySpend = $state(false);

	$effect(() => {
		me().then(
			(u) => (maySpend = ['wallet:read', 'entitlement:purchase'].every((p) => allowed(u.perms, p))),
			() => (maySpend = false)
		);
	});

	const explain = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function show() {
		open = true;
		error = '';
		offer = null;
		try {
			const w = await wallet();
			const unit = w.prices.units.find((u) => u.capability === module.locked?.unit);
			if (!unit) {
				error = MODULES.noOffer;
				return;
			}
			offer = { rial: unit.rial_per_unit, days: parseInt(unit.unit, 10) };
			available = w.available_rial;
		} catch (e) {
			error = explain(e);
		}
	}

	async function buy() {
		busy = true;
		error = '';
		try {
			await runCommand('entitlement.purchase', { feature: module.locked?.feature });
			reload();
		} catch (e) {
			error = explain(e);
		} finally {
			busy = false;
		}
	}
</script>

<p class="about">{MODULES.locked(module.label, MODULES.about[module.id])}</p>
{#if maySpend}<Button variant="primary" onclick={show}>{MODULES.unlock}</Button>{/if}

<Dialog bind:open title={module.label} description={MODULES.about[module.id]}>
	{#if offer}
		<p>{MODULES.offer(offer.rial, offer.days)}</p>
		<p>{MODULES.balance(available)}</p>
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		{#if offer && available >= offer.rial}
			<Button variant="primary" loading={busy} onclick={buy}>{MODULES.confirm}</Button>
		{:else if offer}
			<a href="{base}/wallet">{MODULES.topup}</a>
		{/if}
	{/snippet}
</Dialog>

<style>
	.about {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
