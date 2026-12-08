<script lang="ts">
	import { changePassword, revokeSessions } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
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

<h1>{ACCOUNT.title}</h1>

<section class="panel">
	<h2>{ACCOUNT.changeTitle}</h2>
	<form onsubmit={submit}>
		<div class="field">
			<label for="current">{ACCOUNT.current}</label>
			<input id="current" type="password" bind:value={current} autocomplete="current-password" required />
		</div>
		<div class="field">
			<label for="next">{ACCOUNT.next}</label>
			<input id="next" type="password" bind:value={next} autocomplete="new-password" minlength="8" required />
		</div>
		<div class="field">
			<label for="confirm">{ACCOUNT.confirm}</label>
			<input id="confirm" type="password" bind:value={confirm} autocomplete="new-password" minlength="8" required />
		</div>
		{#if error}<p class="error" role="alert">{error}</p>{/if}
		{#if done}<p role="status">{done}</p>{/if}
		<button type="submit" disabled={busy}>{ACCOUNT.save}</button>
	</form>
</section>

<section class="panel">
	<h2>{ACCOUNT.devicesTitle}</h2>
	<p>{ACCOUNT.devicesHint}</p>
	{#if devicesError}<p class="error" role="alert">{devicesError}</p>{/if}
	{#if devicesDone}<p role="status">{devicesDone}</p>{/if}
	<button type="button" onclick={signOutOthers} disabled={devicesBusy}>{ACCOUNT.revoke}</button>
</section>
