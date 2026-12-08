<script lang="ts">
	import { onDestroy } from 'svelte';
	import { runCommand } from '$lib/api/commands';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { toasts } from '$lib/components/toast.svelte';
	import { SETTINGS } from '$lib/messages/settings';

	const T = SETTINGS.bale;

	/**
	 * Links the owner's Bale chat: get a one-time code, send it to the bot.
	 * The link itself is made by the server when the bot receives the code;
	 * unlinking clears the value and is saved with the form.
	 */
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
	const clock = $derived(`${faDigits(Math.floor(left / 60))}:${faDigits(left % 60).padStart(2, '۰')}`);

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

	async function copy() {
		try {
			await navigator.clipboard.writeText(code);
			toasts.show(T.copied, 'success');
		} catch {
			toasts.show(T.copyFailed, 'danger');
		}
	}

	function unlink() {
		value = null;
		code = '';
	}
</script>

<section class="bale" aria-labelledby="{id}-l">
	<h2 id="{id}-l">{label}</h2>
	{#if value}
		<p class="status"><Badge tone="success">{T.linked}</Badge></p>
		<p class="hint">{T.unlinkHint}</p>
		<div class="row"><Button {id} onclick={unlink}>{T.unlink}</Button></div>
	{:else}
		<p class="hint" id="{id}-help">{T.help}</p>
		{#if code}
			<p class="send">{T.sendCode}</p>
			<div class="code-row">
				<output class="code" dir="ltr" aria-label={T.code}>{code}</output>
				<Button icon="copy" onclick={copy} disabled={left === 0}>{T.copy}</Button>
			</div>
			<p class="hint" aria-live="polite">
				{#if left > 0}{T.expiresIn}: <span dir="ltr">{clock}</span>{:else}{T.expired}{/if}
			</p>
		{/if}
		<div class="row">
			<Button {id} variant={code ? 'secondary' : 'primary'} loading={busy} onclick={getCode} aria-describedby="{id}-help"
				>{code ? T.newCode : T.getCode}</Button
			>
		</div>
		{#if failed}<p class="err" role="alert">{T.failed}</p>{/if}
	{/if}
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</section>

<style>
	.bale {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-md);
	}
	p {
		margin: 0;
	}
	.hint {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.code-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.code {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 1rem;
		border: 1px dashed var(--color-border-strong);
		border-radius: var(--radius-control);
		background: var(--color-surface-sunken);
		font-family: ui-monospace, monospace;
		font-size: var(--font-size-xl);
		font-weight: 700;
		letter-spacing: 0.2em;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	.err {
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
