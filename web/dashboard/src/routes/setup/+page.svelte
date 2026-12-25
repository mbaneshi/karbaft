<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { replaceState } from '$app/navigation';
	import { onMount, tick } from 'svelte';
	import { setupPassword } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, Link, Ltr, TextField } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { SETUP } from '$lib/messages/setup';

	// The token is a credential: read once, then dropped from the address bar.
	const token = page.url.searchParams.get('token') ?? '';
	let password = $state('');
	let confirm = $state('');
	let error = $state('');
	let busy = $state(false);
	let username = $state('');

	onMount(() => {
		// A tick later: on a first load the router is not there yet when this runs.
		if (page.url.search) void tick().then(() => replaceState(`${base}/setup`, {}));
	});

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if ([...password].length < 8) return void (error = SETUP.weak);
		if (password !== confirm) return void (error = SETUP.mismatch);
		busy = true;
		try {
			username = (await setupPassword(token, password)).username;
		} catch (err) {
			if (err instanceof Problem && err.code === 'auth.weak_password') error = SETUP.weak;
			else error = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}

	function enter() {
		location.assign(`${base}/`);
	}
</script>

<main id="main" class="setup">
	<section class="card" aria-labelledby="setup-title">
		{#if username}
			<h1 id="setup-title">{SETUP.doneTitle}</h1>
			<p class="intro">{SETUP.username} <strong><Ltr text={username} /></strong></p>
			<p class="intro">{SETUP.remember}</p>
			<Button variant="primary" onclick={enter}>{SETUP.toDashboard}</Button>
		{:else}
			<h1 id="setup-title">{SETUP.title}</h1>
			{#if token}
				<p class="intro">{SETUP.intro}</p>
				<form onsubmit={submit}>
					<TextField id="password" type="password" label={SETUP.password} hint={SETUP.hint} bind:value={password} autocomplete="new-password" />
					<TextField id="confirm" type="password" label={SETUP.confirm} bind:value={confirm} autocomplete="new-password" />
					{#if error}<p class="error" role="alert">{error}</p>{/if}
					<Button type="submit" variant="primary" loading={busy}>{SETUP.submit}</Button>
				</form>
			{:else}
				<p class="error" role="alert">{SETUP.noToken}</p>
			{/if}
			<p class="alt"><Link href="{base}/login">{SETUP.toLogin}</Link></p>
		{/if}
	</section>
</main>

<style>
	.setup {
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
	.intro strong {
		color: var(--color-text-default);
	}
	.error {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-state-danger);
	}
	.alt {
		margin: var(--space-gap-stack) 0 0;
		text-align: center;
	}
	.card :global(.btn) {
		inline-size: 100%;
	}
</style>
