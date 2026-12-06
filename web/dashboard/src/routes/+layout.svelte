<script lang="ts">
	import '../app.css';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { logout, me, NETWORK_ERROR, Problem, schema } from '$lib/api';
	import { problemMessage } from '$lib/messages';
	import type { Group } from '$lib/types';

	let { children } = $props();

	let groups = $state<Group[]>([]);
	let ready = $state(false);
	let loadError = $state('');

	const onLogin = $derived(page.url.pathname.replace(/\/$/, '') === `${base}/login`);

	$effect(() => {
		loadError = '';
		if (onLogin) {
			ready = true;
			return;
		}
		(async () => {
			try {
				await me();
				groups = (await schema()).groups;
				ready = true;
			} catch (e) {
				if (e instanceof Problem && e.status === 401) await goto(`${base}/login`);
				else loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			}
		})();
	});

	async function signOut() {
		try {
			await logout();
		} catch {
			// the session may already be gone; leave regardless
		}
		groups = [];
		ready = false;
		await goto(`${base}/login`);
	}
</script>

{#if onLogin}
	{@render children()}
{:else if loadError}
	<main><p class="error" role="alert">{loadError}</p></main>
{:else if ready}
	<div class="shell">
		<nav>
			{#each groups as g (g.group)}
				<a
					href="{base}/settings/{g.group}"
					aria-current={page.params.group === g.group ? 'page' : undefined}>{g.label}</a
				>
			{/each}
			<button type="button" onclick={signOut}>خروج</button>
		</nav>
		<main>{@render children()}</main>
	</div>
{/if}
