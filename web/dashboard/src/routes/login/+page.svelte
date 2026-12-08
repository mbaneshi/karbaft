<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { login } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, TextField } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { LOGIN } from '$lib/messages/login';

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

<main id="main" class="login">
	<section class="card" aria-labelledby="login-title">
		<h1 id="login-title">{LOGIN.title}</h1>
		<p class="intro">{LOGIN.intro}</p>
		<form onsubmit={submit}>
			<TextField id="username" label={LOGIN.username} bind:value={username} autocomplete="username" dir="auto" />
			<TextField id="password" type="password" label={LOGIN.password} bind:value={password} autocomplete="current-password" />
			{#if error}<p class="error" role="alert">{error}</p>{/if}
			<Button type="submit" variant="primary" loading={busy}>{LOGIN.submit}</Button>
		</form>
	</section>
</main>

<style>
	.login {
		display: grid;
		place-items: center;
		min-block-size: 100vh;
		padding: var(--space-inset-page);
		background: var(--color-surface-page);
	}
	.card {
		inline-size: min(100%, 24rem);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	h1 {
		margin: 0;
		font-size: var(--font-size-xl);
		color: var(--color-text-brand);
	}
	.intro {
		margin: 0.25rem 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
	.error {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-state-danger);
	}
	form :global(.btn) {
		inline-size: 100%;
	}
</style>
