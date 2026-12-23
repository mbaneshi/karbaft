<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { onMount } from 'svelte';
	import { login, requestCode, signInMethods, verifyCode } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, LanguageSwitch, Tabs, TextField } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { LOGIN } from '$lib/messages/login';
	import { codeDigits, normalizeMobile } from '$lib/phone';

	const tabs = [
		{ value: 'code', label: LOGIN.codeTab },
		{ value: 'password', label: LOGIN.passwordTab }
	];
	let tab = $state('code');
	/** The site cannot send a code (no SMS or Bale provider): the password tab opens instead. */
	let noCode = $state(false);

	// Asked once. Until the answer, and if there is none, the page stays as it opens.
	onMount(() => {
		signInMethods()
			.then((m) => {
				if (m.code) return;
				noCode = true;
				// Not under someone who has already started on the code tab.
				if (tab === 'code' && !phoneInput && !phone) tab = 'password';
			})
			.catch(() => {});
	});

	let username = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	// Code sign-in (#192): phone → code (→ password, for an operator).
	let phoneInput = $state('');
	let phone = $state('');
	let code = $state('');
	let needPassword = $state(false);
	let wait = $state(0);
	let timer: ReturnType<typeof setInterval> | undefined;

	function message(err: unknown): string {
		if (!(err instanceof Problem)) return NETWORK_ERROR;
		if (err.code === 'auth.code_wrong' && err.left !== undefined) return LOGIN.wrongCode(err.left);
		if (err.code === 'auth.password_wrong' && err.left !== undefined) return LOGIN.wrongPassword(err.left);
		return problemMessage(err);
	}

	function countdown(secs: number) {
		clearInterval(timer);
		wait = secs;
		timer = setInterval(() => {
			wait = Math.max(0, wait - 1);
			if (wait === 0) clearInterval(timer);
		}, 1000);
	}
	$effect(() => () => clearInterval(timer));

	async function signedIn() {
		await goto(`${base}/`);
		location.reload();
	}

	async function sendCode(e?: SubmitEvent) {
		e?.preventDefault();
		error = '';
		const p = phone || normalizeMobile(phoneInput);
		if (!p) {
			error = LOGIN.badPhone;
			return;
		}
		busy = true;
		try {
			const sent = await requestCode(p);
			phone = p;
			code = '';
			needPassword = false;
			countdown(sent.resend_after);
		} catch (err) {
			error = message(err);
		} finally {
			busy = false;
		}
	}

	async function submitCode(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		busy = true;
		try {
			await verifyCode(phone, codeDigits(code), needPassword ? password : undefined);
			await signedIn();
		} catch (err) {
			if (err instanceof Problem && err.code === 'auth.password_required') {
				needPassword = true;
				error = '';
			} else {
				error = message(err);
				if (err instanceof Problem && (err.code === 'auth.code_burnt' || err.code === 'auth.code_invalid')) code = '';
			}
		} finally {
			busy = false;
		}
	}

	function otherNumber() {
		phone = '';
		code = '';
		password = '';
		needPassword = false;
		error = '';
	}

	async function submitPassword(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await login(username, password);
			await signedIn();
		} catch (err) {
			error = message(err);
		} finally {
			busy = false;
		}
	}
</script>

<main id="main" class="login">
	<section class="card" aria-labelledby="login-title">
		<h1 id="login-title">{LOGIN.title}</h1>
		<LanguageSwitch />
		<p class="intro">{LOGIN.intro}</p>
		<Tabs items={tabs} bind:value={tab} label={LOGIN.tabsLabel}>
			{#snippet panel(which)}
				{#if which === 'code'}
					{#if !phone}
						<form onsubmit={sendCode}>
							{#if noCode}<p class="hint" data-testid="no-code">{LOGIN.codeUnavailable}</p>{/if}
							<TextField id="phone" type="tel" label={LOGIN.phone} hint={LOGIN.phoneHint} bind:value={phoneInput} autocomplete="tel" inputmode="tel" dir="ltr" />
							{#if error && tab === 'code'}<p class="error" role="alert">{error}</p>{/if}
							<Button type="submit" variant="primary" loading={busy}>{LOGIN.sendCode}</Button>
						</form>
					{:else}
						<form onsubmit={submitCode}>
							<p class="ok" role="status">{LOGIN.codeSent}</p>
							<TextField id="code" label={LOGIN.code} hint={LOGIN.codeHint} bind:value={code} autocomplete="one-time-code" inputmode="numeric" dir="ltr" maxlength={12} />
							{#if needPassword}
								<p class="hint">{LOGIN.passwordNeeded}</p>
								<TextField id="code-password" type="password" label={LOGIN.password} bind:value={password} autocomplete="current-password" />
							{/if}
							{#if error && tab === 'code'}<p class="error" role="alert">{error}</p>{/if}
							<Button type="submit" variant="primary" loading={busy}>{LOGIN.submit}</Button>
							<div class="row">
								<Button type="button" disabled={wait > 0 || busy} onclick={() => sendCode()}>
									{wait > 0 ? LOGIN.resendIn(faDigits(wait)) : LOGIN.resend}
								</Button>
								<Button type="button" onclick={otherNumber}>{LOGIN.otherNumber}</Button>
							</div>
						</form>
					{/if}
				{:else}
					<form onsubmit={submitPassword}>
						<TextField id="username" label={LOGIN.username} bind:value={username} autocomplete="username" dir="auto" />
						<TextField id="password" type="password" label={LOGIN.password} bind:value={password} autocomplete="current-password" />
						{#if error && tab === 'password'}<p class="error" role="alert">{error}</p>{/if}
						<Button type="submit" variant="primary" loading={busy}>{LOGIN.submit}</Button>
					</form>
				{/if}
			{/snippet}
		</Tabs>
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
	.error,
	.ok,
	.hint {
		margin: 0 0 var(--space-gap-stack);
	}
	.error {
		color: var(--color-state-danger);
	}
	.hint,
	.ok {
		color: var(--color-text-muted);
	}
	form > :global(.btn) {
		inline-size: 100%;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-stack);
	}
</style>
