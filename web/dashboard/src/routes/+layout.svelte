<script lang="ts">
	import '../app.css';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { logout, me, modules, NETWORK_ERROR, Problem, schema } from '$lib/api';
	import { ACCOUNT, AGENT, ANALYTICS, OUTBOX, USAGE, problemMessage } from '$lib/messages';
	import { WALLET } from '$lib/wallet';
	import type { EntityInfo, Group } from '$lib/types';

	let { children } = $props();

	let groups = $state<Group[]>([]);
	let entities = $state<EntityInfo[]>([]);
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
				entities = (await modules()).filter((m) => m.enabled).flatMap((m) => m.entities);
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
		entities = [];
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
			{#each entities as e (e.type)}
				<a
					href="{base}/e/{e.type}"
					aria-current={page.params.type === e.type ? 'page' : undefined}>{e.label_plural}</a
				>
			{/each}
			<a href="{base}/agent" aria-current={page.url.pathname.startsWith(`${base}/agent`) ? 'page' : undefined}>{AGENT.nav}</a>
			<a href="{base}/analytics" aria-current={page.url.pathname.startsWith(`${base}/analytics`) ? 'page' : undefined}>{ANALYTICS.nav}</a>
			<a href="{base}/outbox" aria-current={page.url.pathname.startsWith(`${base}/outbox`) ? 'page' : undefined}>{OUTBOX.nav}</a>
			<a href="{base}/usage" aria-current={page.url.pathname.startsWith(`${base}/usage`) ? 'page' : undefined}>{USAGE.nav}</a>
			<a href="{base}/wallet" aria-current={page.url.pathname.startsWith(`${base}/wallet`) ? 'page' : undefined}>{WALLET.nav}</a>
			<a href="{base}/account" aria-current={page.url.pathname.startsWith(`${base}/account`) ? 'page' : undefined}>{ACCOUNT.nav}</a>
			<button type="button" onclick={signOut}>خروج</button>
		</nav>
		<main>{@render children()}</main>
	</div>
{/if}
