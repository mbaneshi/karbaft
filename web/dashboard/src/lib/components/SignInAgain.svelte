<script lang="ts">
	import { tick } from 'svelte';
	import { base } from '$app/paths';
	import { holdWrites, onSignedOut } from '$lib/api/core';
	import { me } from '$lib/api/auth';
	import { LOGIN } from '$lib/messages/login';
	import { OTHER_ACCOUNT, signInAgain } from '$lib/signInAgain.svelte';
	import Button from './Button.svelte';
	import Dialog from './Dialog.svelte';
	import SignInForm from './SignInForm.svelte';
	import { toasts } from './toast.svelte';

	/** The same person may hold other rights now: put in place without drawing the page again. */
	let { onperms }: { onperms: (perms: string[]) => void } = $props();

	/** After «later» only a person opens it again, never something that runs by itself. */
	let put_off = false;
	/** Another person was seen: nothing more is sent from this page, not even as it is left. */
	let gone = false;
	/** Under way while a tab that was seen again is asking who is here. */
	let asking: Promise<boolean> | null = null;
	/** Where the person was, to take them back there. */
	let pressed: HTMLElement | null = null;

	/** Another person's: what the first one typed is never sent as theirs, so to the first page. */
	function leave() {
		gone = true;
		sessionStorage.setItem(OTHER_ACCOUNT, '1');
		location.assign(`${base}/`);
	}

	/** True when it is still the person the page was drawn for. */
	async function same() {
		const who = await me();
		if (who.sub !== signInAgain.sub) {
			leave();
			return false;
		}
		onperms(who.perms);
		return true;
	}

	async function open() {
		if (put_off || signInAgain.open) return;
		signInAgain.open = true;
		await tick();
		// Twice: the tab changes when the site says it cannot send a code.
		for (const after of [50, 500]) setTimeout(first, after);
	}

	/** The first field of the way that is shown, unless the person is in a field already. */
	function first() {
		const fields = [...document.querySelectorAll<HTMLElement>('#again-phone, #again-username')];
		const shown = fields.find((f) => !f.closest('[hidden]'));
		const at = document.activeElement;
		if (!(at instanceof HTMLInputElement) || !at.id.startsWith('again-') || at.closest('[hidden]')) shown?.focus();
	}

	function back(tries = 40) {
		if (!pressed?.isConnected) return;
		// The button that saves is off while its save runs.
		if ((pressed as HTMLButtonElement).disabled && tries > 0) setTimeout(() => back(tries - 1), 50);
		else pressed.focus();
	}

	async function signedIn() {
		if (!(await same())) return;
		signInAgain.open = false;
		// A screen that saves by itself tries once, and says itself how it went.
		if (signInAgain.self) await signInAgain.self();
		else toasts.show(LOGIN.againDone, 'success');
		setTimeout(back, 50);
	}

	// Two writes that fail together open one window: it is a single switch.
	$effect(() => {
		onSignedOut(() => void open());
		holdWrites(() => gone || signInAgain.open || asking || false);
		// A press on a button, by hand or by keyboard; typing on is not one.
		const press = (e: Event) => {
			const button = (e.target as Element).closest?.<HTMLElement>('button');
			if (button && !signInAgain.open) pressed = button;
			put_off &&= signInAgain.open || !button;
		};
		// Another person may have signed in in a second tab: no 401 ever says so.
		const returned = () => {
			if (document.visibilityState !== 'visible' || !signInAgain.sub || signInAgain.open || asking) return;
			// Held writes go once this answers; with no answer they go and are answered for themselves.
			asking = same()
				.then(
					(still) => !still,
					() => false
				)
				.finally(() => (asking = null));
		};
		document.addEventListener('click', press, true);
		document.addEventListener('visibilitychange', returned);
		window.addEventListener('focus', returned);
		return () => {
			onSignedOut(undefined);
			holdWrites(undefined);
			document.removeEventListener('click', press, true);
			document.removeEventListener('visibilitychange', returned);
			window.removeEventListener('focus', returned);
		};
	});

	function later() {
		put_off = true;
		signInAgain.open = false;
	}
</script>

<!-- Escape and the cross are «later» too. -->
<Dialog bind:open={() => signInAgain.open, (v) => (v ? (signInAgain.open = v) : later())} title={LOGIN.againTitle} description={signInAgain.self ? LOGIN.againSelf : LOGIN.againText}>
	<SignInForm idPrefix="again-" onsignedin={signedIn} />
	{#snippet actions()}
		<Button variant="quiet" onclick={later}>{LOGIN.later}</Button>
	{/snippet}
</Dialog>
