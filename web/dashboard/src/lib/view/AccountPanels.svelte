<script lang="ts">
	import {
		changePassword,
		me,
		requestCurrentPhoneCode,
		requestPhoneCode,
		revokeSessions,
		verifyPhone
	} from '$lib/api/auth';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { botLinks, issueLinkCode, revokeBotLink, type BotLink, type LinkCode } from '$lib/api/bot';
	import Button from '$lib/components/Button.svelte';
	import LanguageSwitch from '$lib/components/LanguageSwitch.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { may } from '$lib/session.svelte';
	import { ACCOUNT } from '$lib/messages/account';
	import { problemMessage } from '$lib/messages';
	import { codeDigits, phoneToSend } from '$lib/phone';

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
			await change(current, next);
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
			devicesDone = ACCOUNT.revoked((await signOutAll()).revoked);
		} catch (err) {
			devicesError = message(err);
		} finally {
			devicesBusy = false;
		}
	}

	/**
	 * #192: the verified phone used for code sign-in.
	 *
	 * A whole piece: the heading is the document's (`lib/screens/account.json`).
	 */
	let {
		who = me,
		change = changePassword,
		signOutAll = revokeSessions,
		currentCodeTo = requestCurrentPhoneCode,
		codeTo = requestPhoneCode,
		verify = verifyPhone,
		linksOf = botLinks,
		issueCode = issueLinkCode,
		revokeLink = revokeBotLink
	}: { who?: typeof me; change?: typeof changePassword; signOutAll?: typeof revokeSessions; currentCodeTo?: typeof requestCurrentPhoneCode; codeTo?: typeof requestPhoneCode; verify?: typeof verifyPhone; linksOf?: typeof botLinks; issueCode?: typeof issueLinkCode; revokeLink?: typeof revokeBotLink } = $props();
	let phoneHint = $state<string | null>(null);
	let phoneInput = $state('');
	let phonePending = $state('');
	let phoneCode = $state('');
	let phoneBusy = $state(false);
	let phoneError = $state('');
	let phoneNote = $state('');
	/** A change needs the password, or a code sent to the current phone. */
	let phonePassword = $state('');
	let currentCode = $state('');

	async function sendCurrentCode() {
		phoneError = '';
		phoneNote = '';
		phoneBusy = true;
		try {
			await currentCodeTo();
			phoneNote = ACCOUNT.phoneCurrentSent;
		} catch (err) {
			phoneError = message(err);
		} finally {
			phoneBusy = false;
		}
	}

	async function loadMe() {
		try {
			phoneHint = (await who())?.phone ?? null;
		} catch (err) {
			phoneError = message(err);
		}
	}
	$effect(() => {
		void loadMe();
	});

	async function sendPhoneCode(e: SubmitEvent) {
		e.preventDefault();
		phoneError = '';
		phoneNote = '';
		const p = phoneToSend(phoneInput);
		if (!p) {
			phoneError = ACCOUNT.phoneBad;
			return;
		}
		const old = codeDigits(currentCode);
		if (!phonePassword && !old) {
			phoneError = phoneHint ? ACCOUNT.phoneProofOld : ACCOUNT.phoneProof;
			return;
		}
		phoneBusy = true;
		try {
			await codeTo(p, phonePassword ? { password: phonePassword } : { current_code: old });
			phonePassword = currentCode = '';
			phonePending = p;
			phoneCode = '';
			phoneNote = ACCOUNT.phoneSent;
		} catch (err) {
			phoneError = message(err);
		} finally {
			phoneBusy = false;
		}
	}

	async function confirmPhone(e: SubmitEvent) {
		e.preventDefault();
		phoneError = '';
		phoneBusy = true;
		try {
			await verify(phonePending, codeDigits(phoneCode));
			phonePending = phoneInput = phoneCode = '';
			phoneNote = ACCOUNT.phoneDone;
			await loadMe();
		} catch (err) {
			phoneError = message(err);
		} finally {
			phoneBusy = false;
		}
	}

	/** Chat link: a one-time code (shown once, with a countdown) and the active links. */
	let code = $state<LinkCode | null>(null);
	let now = $state(Date.now());
	let links = $state<BotLink[]>([]);
	let chatBusy = $state(false);
	let chatError = $state('');
	let chatNote = $state('');
	let unlinking = $state(new Set<BotLink['id']>());

	const remaining = $derived(code ? Math.max(0, Math.floor((Date.parse(code.expires_at) - now) / 1000)) : 0);
	const mmss = $derived(faDigits(`${String(Math.floor(remaining / 60)).padStart(2, '0')}:${String(remaining % 60).padStart(2, '0')}`));

	$effect(() => {
		if (!code) return;
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	async function loadLinks() {
		try {
			links = (await linksOf()).links;
		} catch (err) {
			chatError = message(err);
		}
	}
	$effect(() => {
		void loadLinks();
	});

	async function issue() {
		chatBusy = true;
		chatError = '';
		chatNote = '';
		try {
			code = await issueCode();
			now = Date.now();
		} catch (err) {
			chatError = message(err);
		} finally {
			chatBusy = false;
		}
	}
	async function copyCode() {
		if (!code) return;
		try {
			await navigator.clipboard.writeText(code.code);
			chatNote = ACCOUNT.chatCopied;
		} catch {
			chatNote = ACCOUNT.chatCopyFailed;
		}
	}
	async function unlink(id: BotLink['id']) {
		if (unlinking.has(id)) return;
		chatError = '';
		unlinking = new Set(unlinking).add(id);
		try {
			await revokeLink(id);
			links = links.filter((l) => l.id !== id);
		} catch (err) {
			chatError = message(err);
		} finally {
			const next = new Set(unlinking);
			next.delete(id);
			unlinking = next;
		}
	}
</script>

<PageHeader title={ACCOUNT.title} />
<LanguageSwitch />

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

	<section class="card" aria-labelledby="account-phone">
		<h2 id="account-phone">{ACCOUNT.phoneTitle}</h2>
		<p class="hint">{ACCOUNT.phoneHint}</p>
		<p>{phoneHint ? ACCOUNT.phoneCurrent(phoneHint) : ACCOUNT.phoneNone}</p>
		{#if phonePending}
			<form onsubmit={confirmPhone}>
				<TextField id="phone-code" label={ACCOUNT.phoneCode} bind:value={phoneCode} autocomplete="one-time-code" inputmode="numeric" dir="ltr" required />
				{#if phoneError}<p class="error" role="alert">{phoneError}</p>{/if}
				{#if phoneNote}<p class="ok" role="status">{phoneNote}</p>{/if}
				<Button type="submit" variant="primary" loading={phoneBusy}>{ACCOUNT.phoneVerify}</Button>
			</form>
		{:else}
			<form onsubmit={sendPhoneCode}>
				<TextField id="phone-new" type="tel" label={ACCOUNT.phoneNew} bind:value={phoneInput} autocomplete="tel" inputmode="tel" dir="ltr" required />
				<p class="hint">{phoneHint ? ACCOUNT.phoneProofOld : ACCOUNT.phoneProof}</p>
				<TextField id="phone-password" type="password" label={ACCOUNT.phonePassword} bind:value={phonePassword} autocomplete="current-password" required={!phoneHint} />
				{#if phoneHint}
					<TextField id="phone-current-code" label={ACCOUNT.phoneCurrentCode} bind:value={currentCode} autocomplete="one-time-code" inputmode="numeric" dir="ltr" />
					<Button onclick={sendCurrentCode} loading={phoneBusy}>{ACCOUNT.phoneCurrentSend}</Button>
				{/if}
				{#if phoneError}<p class="error" role="alert">{phoneError}</p>{/if}
				{#if phoneNote}<p class="ok" role="status">{phoneNote}</p>{/if}
				<Button type="submit" variant="primary" loading={phoneBusy}>{ACCOUNT.phoneSend}</Button>
			</form>
		{/if}
	</section>

	<section class="card" aria-labelledby="account-devices">
		<h2 id="account-devices">{ACCOUNT.devicesTitle}</h2>
		<p class="hint">{ACCOUNT.devicesHint}</p>
		{#if devicesError}<p class="error" role="alert">{devicesError}</p>{/if}
		{#if devicesDone}<p class="ok" role="status">{devicesDone}</p>{/if}
		<Button variant="danger" onclick={signOutOthers} loading={devicesBusy}>{ACCOUNT.revoke}</Button>
	</section>

	{#if may('agent:chat')}
	<section class="card" aria-labelledby="account-chat">
		<h2 id="account-chat">{ACCOUNT.chatTitle}</h2>
		<p class="hint">{ACCOUNT.chatHint}</p>
		{#if chatError}<p class="error" role="alert">{chatError}</p>{/if}
		{#if code && remaining === 0}
			<p class="hint" role="status">{ACCOUNT.chatExpired}</p>
		{:else if code}
			<div class="code-box" aria-label={ACCOUNT.chatCode}>
				<Ltr code text={code.code} />
				<p class="hint">{ACCOUNT.chatCodeHint}</p>
				<p class="hint">{ACCOUNT.chatExpiresIn(mmss)}</p>
				<Button onclick={copyCode}>{ACCOUNT.chatCopy}</Button>
				{#if chatNote}<p class="ok" role="status">{chatNote}</p>{/if}
			</div>
		{/if}
		<div class="actions">
			<Button variant="primary" onclick={issue} loading={chatBusy}>{ACCOUNT.chatIssue}</Button>
			<Button onclick={loadLinks}>{ACCOUNT.chatRefresh}</Button>
		</div>
		<h3>{ACCOUNT.chatLinksTitle}</h3>
		{#if links.length === 0}
			<p class="hint">{ACCOUNT.chatNoLinks}</p>
		{:else}
			<ul class="links">
				{#each links as l (l.id)}
					<li>
						<dl>
							<div><dt>{ACCOUNT.chatCreated}</dt><dd>{jalali(l.created_at)}</dd></div>
							<div><dt>{ACCOUNT.chatExpiresAt}</dt><dd>{jalali(l.expires_at)}</dd></div>
							<div><dt>{ACCOUNT.chatLastUsed}</dt><dd>{l.last_used_at ? jalali(l.last_used_at) : ACCOUNT.chatNever}</dd></div>
						</dl>
						<Button variant="danger" aria-label={ACCOUNT.chatUnlinkFor(jalali(l.created_at))} loading={unlinking.has(l.id)} onclick={() => unlink(l.id)}>{ACCOUNT.chatUnlink}</Button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
	{/if}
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
	h3 {
		margin: var(--space-gap-stack) 0 var(--space-gap-inline);
		font-size: var(--font-size-md);
	}
	.code-box {
		margin-block-end: var(--space-gap-stack);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		font-size: var(--font-size-lg);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	.links {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	.links li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	.links dl {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem var(--space-gap-stack);
		margin: 0;
	}
	.links dt {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.links dd {
		margin: 0;
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
