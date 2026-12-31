<script lang="ts">
	import { onMount } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me, requestCurrentPhoneCode } from '$lib/api/auth';
	import { problemMessage } from '$lib/messages';
	import { ACCOUNT } from '$lib/messages/account';
	import Button from './Button.svelte';
	import TextField from './TextField.svelte';

	/** The password or a code sent to the account's phone, asked where the server does. */
	let { id, password = $bindable(''), code = $bindable('') }: { id: string; password?: string; code?: string } = $props();

	let hasPhone = $state(false);
	let busy = $state(false);
	let note = $state('');

	onMount(() => {
		me()
			.then((u) => (hasPhone = !!u?.phone))
			.catch(() => {});
	});

	async function send() {
		busy = true;
		note = '';
		try {
			await requestCurrentPhoneCode();
			note = ACCOUNT.phoneCurrentSent;
		} catch (e) {
			note = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<div class="proof">
	<p>{ACCOUNT.proofAsk}</p>
	<TextField id="{id}-password" type="password" label={ACCOUNT.phonePassword} bind:value={password} autocomplete="current-password" />
	{#if hasPhone}
		<TextField id="{id}-code" label={ACCOUNT.phoneCurrentCode} bind:value={code} autocomplete="one-time-code" inputmode="numeric" dir="ltr" />
		<Button onclick={send} loading={busy}>{ACCOUNT.phoneCurrentSend}</Button>
	{/if}
	{#if note}<p role="status">{note}</p>{/if}
</div>

<style>
	.proof {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	.proof :global(.kit-field) {
		align-self: stretch;
	}
	p {
		margin: 0;
	}
</style>
