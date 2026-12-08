<script lang="ts">
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { topup } from '$lib/api/wallet';
	import { problemMessage } from '$lib/messages';
	import { goToGateway, MAX_TOPUP_RIAL, MIN_TOPUP_RIAL, WALLET } from '$lib/wallet';

	let amount = $state<number | null>(null);
	let busy = $state(false);
	let error = $state('');

	// Set by the server after the gateway's callback: /admin/wallet?topup=ok
	const returned = $derived(page.url.searchParams.get('topup'));
	const returnedMessage = $derived(returned ? (WALLET.status[returned] ?? WALLET.status.unknown) : '');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		const rial = Math.trunc(Number(amount));
		if (!Number.isFinite(rial) || rial < MIN_TOPUP_RIAL) {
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
			goToGateway(start.redirect_url);
		} catch (err) {
			error = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
			busy = false;
		}
	}
</script>

<h1>{WALLET.title}</h1>

{#if returnedMessage}
	<p role="status" class={returned === 'ok' ? '' : 'error'}>{returnedMessage}</p>
{/if}

<section class="card">
	<h2>{WALLET.topupTitle}</h2>
	<form onsubmit={submit}>
		<div class="field">
			<label for="amount">{WALLET.amount}</label>
			<input
				id="amount"
				type="number"
				inputmode="numeric"
				dir="ltr"
				min={MIN_TOPUP_RIAL}
				max={MAX_TOPUP_RIAL}
				step="1"
				bind:value={amount}
				required
			/>
			<small>{WALLET.hint}</small>
		</div>
		{#if error}<p class="error" role="alert">{error}</p>{/if}
		<button type="submit" disabled={busy}>{WALLET.submit}</button>
	</form>
</section>
