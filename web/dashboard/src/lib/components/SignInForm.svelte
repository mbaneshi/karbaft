<script lang="ts">
	import { onMount } from 'svelte';
	import { login, requestCode, signInMethods, verifyCode } from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { LOGIN } from '$lib/messages/login';
	import { codeDigits, phoneToSend } from '$lib/phone';
	import Button from './Button.svelte';
	import Tabs from './Tabs.svelte';
	import TextField from './TextField.svelte';

	/** The two ways to sign in, for the sign-in screen and the window over a page. */
	interface Props {
		onsignedin: () => void | Promise<void>;
		/** Keeps the fields' ids apart from those of the page underneath. */
		idPrefix?: string;
	}
	let { onsignedin, idPrefix = '' }: Props = $props();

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

	async function sendCode(e?: SubmitEvent) {
		e?.preventDefault();
		error = '';
		const p = phone || phoneToSend(phoneInput);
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
			await onsignedin();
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
			await onsignedin();
		} catch (err) {
			error = message(err);
		} finally {
			busy = false;
		}
	}
</script>

<Tabs items={tabs} bind:value={tab} label={LOGIN.tabsLabel}>
	{#snippet panel(which)}
		{#if which === 'code'}
			{#if !phone}
				<form onsubmit={sendCode}>
					{#if noCode}<p class="hint" data-testid="no-code">{LOGIN.codeUnavailable}</p>{/if}
					<TextField id="{idPrefix}phone" type="tel" label={LOGIN.phone} hint={LOGIN.phoneHint} bind:value={phoneInput} autocomplete="tel" inputmode="tel" dir="ltr" />
					{#if error && tab === 'code'}<p class="error" role="alert">{error}</p>{/if}
					<Button type="submit" variant="primary" loading={busy}>{LOGIN.sendCode}</Button>
				</form>
			{:else}
				<form onsubmit={submitCode}>
					<p class="ok" role="status">{LOGIN.codeSent}</p>
					<TextField id="{idPrefix}code" label={LOGIN.code} hint={LOGIN.codeHint} bind:value={code} autocomplete="one-time-code" inputmode="numeric" dir="ltr" maxlength={12} />
					{#if needPassword}
						<p class="hint">{LOGIN.passwordNeeded}</p>
						<TextField id="{idPrefix}code-password" type="password" label={LOGIN.password} bind:value={password} autocomplete="current-password" />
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
				<TextField id="{idPrefix}username" label={LOGIN.username} bind:value={username} autocomplete="username" dir="auto" />
				<TextField id="{idPrefix}password" type="password" label={LOGIN.password} bind:value={password} autocomplete="current-password" />
				{#if error && tab === 'password'}<p class="error" role="alert">{error}</p>{/if}
				<Button type="submit" variant="primary" loading={busy}>{LOGIN.submit}</Button>
			</form>
		{/if}
	{/snippet}
</Tabs>

<style>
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
