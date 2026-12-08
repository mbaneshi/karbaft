<script lang="ts">
	import { onDestroy } from 'svelte';
	import { runCommand } from '$lib/api/commands';
	import { UI } from '$lib/messages/ui';

	let {
		id,
		label,
		value = $bindable(null),
		error
	}: { id: string; label: string; value: string | null | undefined; error?: string } = $props();

	let code = $state('');
	let expiresAt = $state(0);
	let now = $state(Date.now());
	let failed = $state(false);
	let busy = $state(false);
	const timer = setInterval(() => (now = Date.now()), 1000);
	onDestroy(() => clearInterval(timer));

	const left = $derived(Math.max(0, Math.floor((expiresAt - now) / 1000)));
	const clock = $derived(
		`${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`
	);

	async function getCode() {
		busy = true;
		failed = false;
		try {
			const res = await runCommand<{ code: string; expires_at: string }>('notify.link_code', {});
			code = res.code;
			expiresAt = new Date(res.expires_at).getTime();
			now = Date.now();
		} catch {
			failed = true;
		} finally {
			busy = false;
		}
	}

	function unlink() {
		value = null;
		code = '';
	}
</script>

<div class="field" role="group" aria-labelledby="{id}-l">
	<span id="{id}-l">{label}</span>
	{#if value}
		<p class="ok">{UI.baleLinked}</p>
		<button type="button" onclick={unlink}>{UI.baleUnlink}</button>
	{:else}
		<button type="button" disabled={busy} onclick={getCode}>{UI.baleGetCode}</button>
		{#if code}
			<p>{UI.baleSendCode}</p>
			<p class="code" dir="ltr">{code}</p>
			<p>
				{#if left > 0}{UI.baleExpiresIn}: <span dir="ltr">{clock}</span>{:else}{UI.baleExpired}{/if}
			</p>
		{/if}
		{#if failed}<p class="error" role="alert">{UI.baleFailed}</p>{/if}
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
	.code {
		font-size: var(--font-size-xl);
		letter-spacing: 0.2em;
		font-weight: 600;
	}
</style>
