<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { modules } from '$lib/api/modules';
	import { topup } from '$lib/api/wallet';
	import { Button, NumberField, PageHeader } from '$lib/components';
	import { LessonLinks } from '$lib/components/patterns';
	import { SCREEN_LESSONS } from '$lib/lessons';
	import { problemMessage } from '$lib/messages';
	import { featureId, featurePath, prefillAmount, rememberedFeature, rememberFeature } from '$lib/unlockReturn';
	import { goToGateway, MAX_TOPUP_RIAL, MIN_TOPUP_RIAL, WALLET } from '$lib/wallet';

	// Filled in when a locked feature's sheet sent the owner here.
	let amount = $state(prefillAmount(page.url.searchParams.get('amount')));
	let busy = $state(false);
	let error = $state('');

	// Set by the server after the gateway's callback: /admin/wallet?topup=ok
	const returned = $derived(page.url.searchParams.get('topup'));
	const returnedMessage = $derived(returned ? (WALLET.status[returned] ?? WALLET.status.unknown) : '');

	/** The feature this top-up is for: named in the address, or kept from before the gateway. */
	const feature =
		featureId(page.url.searchParams.get('for')) ?? (page.url.searchParams.has('topup') ? rememberedFeature() : null);
	/** A link back to it, when the payment was not confirmed. */
	let back = $state('');

	// Back from the gateway: on to the feature only when the server says the payment
	// was confirmed, and only for a feature the server lists.
	onMount(async () => {
		if (!returned || !feature) return;
		try {
			if (!(await modules()).some((m) => m.id === feature)) return;
		} catch {
			return; // the result stays on this page
		}
		const path = `${base}${featurePath(feature)}`;
		if (returned !== 'ok') {
			back = path;
			return;
		}
		rememberFeature(null);
		await goto(path, { replaceState: true });
	});

	/** Who has left while the payment was opened is somewhere else on purpose: not sent to the gateway from there. */
	let left = false;
	onDestroy(() => (left = true));

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		const rial = Math.trunc(Number(amount));
		if (amount === null || !Number.isFinite(rial) || rial < MIN_TOPUP_RIAL) {
			error = WALLET.tooLow;
			return;
		}
		if (rial > MAX_TOPUP_RIAL) {
			error = WALLET.tooHigh;
			return;
		}
		busy = true;
		try {
			const start = await topup(rial);
			if (left) return;
			rememberFeature(feature);
			goToGateway(start.redirect_url);
		} catch (err) {
			error = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
			busy = false;
		}
	}
</script>

<PageHeader title={WALLET.title}>
	{#snippet actions()}
		<LessonLinks ids={SCREEN_LESSONS.wallet} />
	{/snippet}
</PageHeader>

{#if returnedMessage}
	<p role="status" class="returned" class:bad={returned !== 'ok'}>{returnedMessage}</p>
	{#if back}<p><a href={back}>{WALLET.backToFeature}</a></p>{/if}
{/if}

<section class="card" aria-labelledby="wallet-topup">
	<h2 id="wallet-topup">{WALLET.topupTitle}</h2>
	<form onsubmit={submit} novalidate>
		<NumberField id="amount" label={WALLET.amount} bind:value={amount} min={MIN_TOPUP_RIAL} max={MAX_TOPUP_RIAL} hint={feature ? `${WALLET.hint} ${WALLET.thenFeature}` : WALLET.hint} error={error || undefined} required />
		<Button type="submit" variant="primary" loading={busy}>{WALLET.submit}</Button>
	</form>
</section>

<style>
	.card {
		max-inline-size: 32rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	.returned {
		max-inline-size: 32rem;
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-success);
		border-radius: var(--radius-card);
	}
	.returned.bad {
		border-color: var(--color-state-danger);
	}
</style>
