<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { login } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { problemMessage } from '$lib/messages';

	let username = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await login(username, password);
			await goto(`${base}/settings/site`);
			location.reload();
		} catch (err) {
			error = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<div class="card">
	<h1>ورود</h1>
	<form onsubmit={submit}>
		<div class="field">
			<label for="username">نام کاربری</label>
			<input id="username" type="text" bind:value={username} autocomplete="username" />
		</div>
		<div class="field">
			<label for="password">گذرواژه</label>
			<input id="password" type="password" bind:value={password} autocomplete="current-password" />
		</div>
		{#if error}<p class="error" role="alert">{error}</p>{/if}
		<button type="submit" disabled={busy}>ورود</button>
	</form>
</div>
