<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { LanguageSwitch } from '$lib/components';
	import SignInForm from '$lib/components/SignInForm.svelte';
	import { LOGIN } from '$lib/messages/login';

	async function signedIn() {
		await goto(`${base}/`);
		location.reload();
	}
</script>

<main id="main" class="login">
	<section class="card" aria-labelledby="login-title">
		<h1 id="login-title">{LOGIN.title}</h1>
		<LanguageSwitch />
		<p class="intro">{LOGIN.intro}</p>
		<SignInForm onsignedin={signedIn} />
		<p class="forgot">{LOGIN.forgot}</p>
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
	.forgot {
		margin: var(--space-gap-stack) 0 0;
		color: var(--color-text-muted);
	}
</style>
