<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { runCommand } from '$lib/api/commands';
	import { wallet } from '$lib/api/wallet';
	import { Button, Dialog } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { MODULES } from '$lib/messages/modules';
	import type { ModuleInfo } from '$lib/types';

	/** The sheet of a locked or ending feature: what it does, what it takes, and one action. */
	let {
		module,
		reload,
		land
	}: {
		module: ModuleInfo;
		reload: () => void;
		/** Loads a screen of the panel afresh, so its menu and types are read again. */
		land: (path: string) => void;
	} = $props();

	let open = $state(false);
	let offer = $state<{ unit: string; rial: number } | null>(null);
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

	const target = $derived(module.locked ?? module.renewable);
	const action = $derived(module.locked ? MODULES.unlock : MODULES.renew);

	/** The panel cannot fill it: not sold as a page that would stay empty. */
	const blocked = $derived(module.setup?.path === null);
	const todo = $derived(module.setup && (blocked ? MODULES.notLoaded : MODULES.needs[module.id]));

	const explain = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		offer = null;
		try {
			const w = await wallet();
			const unit = w.prices.units.find((u) => u.capability === target?.unit);
			if (!unit) {
				error = MODULES.noOffer;
				return;
			}
			offer = { unit: unit.unit, rial: unit.rial_per_unit };
			available = w.available_rial;
		} catch (e) {
			error = explain(e);
		}
	}

	async function show() {
		open = true;
		error = '';
		await load();
	}

	async function buy() {
		if (!offer) return;
		busy = true;
		error = '';
		try {
			await runCommand('entitlement.purchase', { feature: target?.feature, unit: offer.unit, amount_rial: offer.rial });
			open = false;
			// Bought with nothing in it yet: straight to where it is filled in.
			const path = module.setup?.path;
			if (path) land(`${base}${path}`);
			else reload();
		} catch (e) {
			if (e instanceof Problem && e.error_codes?.['/amount_rial'] === 'price_changed') {
				error = MODULES.priceChanged;
				await load();
			} else {
				error = explain(e);
			}
		} finally {
			busy = false;
		}
	}
</script>

<p class="about">
	{module.locked
		? MODULES.locked(module.label, MODULES.about[module.id])
		: MODULES.ending(module.label, jalali(module.renewable?.expires_at))}
</p>
{#if maySpend}<Button variant="primary" onclick={show}>{action}</Button>{/if}

<Dialog bind:open title={module.label} description={MODULES.about[module.id]}>
	{#if todo}<p>{todo}</p>{/if}
	{#if offer}
		<p>{MODULES.offer(offer.rial, parseInt(offer.unit, 10))}</p>
		<p>{MODULES.balance(available)}</p>
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		{#if blocked}
			<!-- Nothing to pay for until the list is loaded. -->
		{:else if offer && available >= offer.rial}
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
