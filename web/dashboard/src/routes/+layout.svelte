<script lang="ts">
	import '$lib/tokens/tokens.css';
	import '../app.css';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { logout, me } from '$lib/api/auth';
	import { modules } from '$lib/api/modules';
	import { schema } from '$lib/api/settings';
	import { buildMenu, isCurrent, routeMenus, type MenuContext } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { SHELL } from '$lib/messages/shell';

	let { children } = $props();

	let ctx = $state<MenuContext>({ groups: [], entities: [], perms: [] });
	let ready = $state(false);
	let loadError = $state('');

	const onLogin = $derived(page.url.pathname.replace(/\/$/, '') === `${base}/login`);
	// Entries come from each route's own `menu.ts` (see `$lib/menu`).
	const menu = $derived(buildMenu(routeMenus, ctx));
	const path = $derived(page.url.pathname.slice(base.length));

	$effect(() => {
		loadError = '';
		if (onLogin) {
			ready = true;
			return;
		}
		(async () => {
			try {
				const user = await me();
				const groups = (await schema()).groups;
				const entities = (await modules()).filter((m) => m.enabled).flatMap((m) => m.entities);
				ctx = { groups, entities, perms: user.perms };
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
		ctx = { groups: [], entities: [], perms: [] };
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
		<nav aria-label={SHELL.menu}>
			{#each menu as item (item.href)}
				<a href="{base}{item.href}" aria-current={isCurrent(item, path) ? 'page' : undefined}>{item.label}</a>
			{/each}
			<button type="button" onclick={signOut}>{SHELL.signOut}</button>
		</nav>
		<main>{@render children()}</main>
	</div>
{/if}
