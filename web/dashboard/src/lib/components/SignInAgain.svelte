<script lang="ts">
	import { onSignedOut } from '$lib/api/core';
	import { me } from '$lib/api/auth';
	import { LOGIN } from '$lib/messages/login';
	import { OTHER_ACCOUNT, signInAgain } from '$lib/signInAgain.svelte';
	import Button from './Button.svelte';
	import Dialog from './Dialog.svelte';
	import SignInForm from './SignInForm.svelte';

	// Two writes that fail together open one window: it is a single switch.
	$effect(() => {
		onSignedOut(() => (signInAgain.open = true));
		return () => onSignedOut(undefined);
	});

	async function signedIn() {
		const who = await me();
		if (who.sub === signInAgain.sub) signInAgain.open = false;
		else {
			// Another person's: what the first one typed is never sent as theirs.
			sessionStorage.setItem(OTHER_ACCOUNT, '1');
			location.reload();
		}
	}
</script>

<Dialog bind:open={signInAgain.open} title={LOGIN.againTitle} description={LOGIN.againText}>
	<SignInForm idPrefix="again-" onsignedin={signedIn} />
	{#snippet actions()}
		<Button variant="quiet" onclick={() => (signInAgain.open = false)}>{LOGIN.later}</Button>
	{/snippet}
</Dialog>
