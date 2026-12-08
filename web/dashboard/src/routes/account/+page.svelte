<script lang="ts">
	import { changePassword, revokeSessions } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, PageHeader, TextField } from '$lib/components';
	import { ACCOUNT } from '$lib/messages/account';
	import { problemMessage } from '$lib/messages';

	let current = $state('');
	let next = $state('');
	let confirm = $state('');
	let busy = $state(false);
	let error = $state('');
	let done = $state('');

	let devicesBusy = $state(false);
	let devicesError = $state('');
	let devicesDone = $state('');

	function message(e: unknown): string {
		return e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		done = '';
		if (next !== confirm) {
			error = ACCOUNT.mismatch;
			return;
		}
		busy = true;
		try {
			await changePassword(current, next);
			current = next = confirm = '';
			done = ACCOUNT.saved;
		} catch (err) {
			error = message(err);
		} finally {
			busy = false;
		}
	}

	async function signOutOthers() {
		devicesBusy = true;
		devicesError = '';
		devicesDone = '';
		try {
			devicesDone = ACCOUNT.revoked((await revokeSessions()).revoked);
		} catch (err) {
			devicesError = message(err);
		} finally {
			devicesBusy = false;
		}
	}
</script>

<PageHeader title={ACCOUNT.title} />

<div class="panels">
	<section class="card" aria-labelledby="account-password">
		<h2 id="account-password">{ACCOUNT.changeTitle}</h2>
		<form onsubmit={submit}>
			<TextField id="current" type="password" label={ACCOUNT.current} bind:value={current} autocomplete="current-password" required />
			<TextField id="next" type="password" label={ACCOUNT.next} bind:value={next} autocomplete="new-password" minlength={8} required />
			<TextField id="confirm" type="password" label={ACCOUNT.confirm} bind:value={confirm} autocomplete="new-password" minlength={8} required />
			{#if error}<p class="error" role="alert">{error}</p>{/if}
			{#if done}<p class="ok" role="status">{done}</p>{/if}
			<Button type="submit" variant="primary" loading={busy}>{ACCOUNT.save}</Button>
		</form>
	</section>

	<section class="card" aria-labelledby="account-devices">
		<h2 id="account-devices">{ACCOUNT.devicesTitle}</h2>
		<p class="hint">{ACCOUNT.devicesHint}</p>
		{#if devicesError}<p class="error" role="alert">{devicesError}</p>{/if}
		{#if devicesDone}<p class="ok" role="status">{devicesDone}</p>{/if}
		<Button variant="danger" onclick={signOutOthers} loading={devicesBusy}>{ACCOUNT.revoke}</Button>
	</section>
</div>

<style>
	.panels {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-section);
		max-inline-size: 32rem;
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	.hint {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
	.error,
	.ok {
		margin: 0 0 var(--space-gap-stack);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
