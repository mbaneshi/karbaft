<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { runCommand } from '$lib/api/commands';
	import { wallet } from '$lib/api/wallet';
	import { Button, Dialog } from '$lib/components';
	import { jalaliDate } from '$lib/jalali';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { MODULES } from '$lib/messages/modules';
	import type { ModuleInfo } from '$lib/types';
	import { topupPath } from '$lib/unlockReturn';
	import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from '$lib/walletLimits';

	/** The sheet of a locked or ending feature: what it does, what it takes, and one action. */
	let {
		module,
		reload,
		land,
		openNow = false,
		onopened
	}: {
		module: ModuleInfo;
		reload: () => void;
		/** Loads a screen of the panel afresh, so its menu and types are read again. */
		land: (path: string) => void;
		/** Open the sheet on arrival: the owner is back from the wallet. */
		openNow?: boolean;
		onopened?: () => void;
	} = $props();

	let open = $state(false);
	let offer = $state<{ unit: string; rial: number } | null>(null);
	let available = $state(0);
	let error = $state('');
	let busy = $state(false);
	/** The sheet shows a price: only for someone who may pay it. Unknown counts as no. */
	let maySpend = $state(false);

	let mayTopup = $state(false);

	$effect(() => {
		me().then(
			(u) => {
				maySpend = ['wallet:read', 'entitlement:purchase'].every((p) => allowed(u.perms, p));
				mayTopup = allowed(u.perms, 'wallet:topup');
			},
			() => (maySpend = false)
		);
	});

	$effect(() => {
		if (openNow && maySpend && target) {
			untrack(() => {
				show();
				onopened?.();
			});
		}
	});

	const target = $derived(module.locked ?? module.renewable);
	const endedAt = $derived(module.locked?.ended_at);
	const action = $derived(module.locked && !endedAt ? MODULES.unlock : MODULES.renew);
	/** Whether an ended period has a price now; asked only for someone who may pay it. */
	let priced = $state<boolean | null>(null);
	$effect(() => {
		if (!endedAt || !maySpend) return;
		const unit = module.locked?.unit;
		wallet().then(
			(w) => (priced = w.prices.units.some((u) => u.capability === unit)),
			() => (priced = null) // the sheet says why it cannot be read
		);
	});

	/** What the wallet lacks for the offer shown; zero when it is enough. */
	const missing = $derived(offer ? Math.max(offer.rial - available, 0) : 0);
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
			} else if (e instanceof Problem && e.error_codes?.['/feature'] === 'insufficient_funds') {
				// The balance fell since it was read: read it again and show the shortfall.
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
	{endedAt
		? MODULES.ended(module.label, jalaliDate(endedAt))
		: module.locked
			? MODULES.locked(module.label, MODULES.about[module.id])
			: MODULES.ending(module.label, jalaliDate(module.renewable?.expires_at))}
</p>
{#if endedAt && (module.setup?.path === null || priced === false)}
	<p class="about">{MODULES.cannotRenew}</p>
{:else if maySpend}
	<Button variant="primary" onclick={show}>{action}</Button>
{/if}

<Dialog bind:open title={module.label} description={MODULES.about[module.id]}>
	{#if todo}<p>{todo}</p>{/if}
	{#if offer}
		<p>{MODULES.offer(offer.rial, parseInt(offer.unit, 10))}</p>
		<p>{MODULES.balance(available)}</p>
		{#if missing && !blocked}
			<p>{MODULES.missing(missing)}</p>
			{#if !mayTopup}
				<p>{MODULES.noTopupRight}</p>
			{:else if missing < MIN_TOPUP_RIAL}
				<p>{MODULES.minTopup(MIN_TOPUP_RIAL)}</p>
			{:else if missing > MAX_TOPUP_RIAL}
				<p>{MODULES.maxTopup(MAX_TOPUP_RIAL)}</p>
			{/if}
		{/if}
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	{#snippet actions()}
		{#if blocked}
			<!-- Nothing to pay for until the list is loaded. -->
		{:else if offer && !missing}
			<Button variant="primary" loading={busy} onclick={buy}>{MODULES.confirm}</Button>
		{:else if offer && mayTopup}
			<Button variant="primary" onclick={() => goto(`${base}${topupPath(module.id, missing)}`)}>{MODULES.topup}</Button>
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
