<script lang="ts">
	import '$lib/tokens/tokens.css';
	import '$lib/components/kit.css';
	import '$lib/components/overlays.css';
	import '../app.css';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { logout, me } from '$lib/api/auth';
	import { modules } from '$lib/api/modules';
	import { schema } from '$lib/api/settings';
	import { conversations } from '$lib/api/agent';
	import { siteInfo } from '$lib/api/site';
	import { BitsConfig } from 'bits-ui';
	import { applyLocale, DIR } from '$lib/i18n';
	import AppShell from '$lib/components/frame/AppShell.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import { colorMode } from '$lib/components/mode.svelte';
	import type { Crumb } from '$lib/components/types';
	import { buildMenu, currentEntry, routeMenus, type MenuContext } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';

	let { children } = $props();

	colorMode.init();

	let ctx = $state<MenuContext>({ groups: [], entities: [], perms: [] });
	let username = $state('');
	let siteName = $state<string>(KIT.home);
	let ready = $state(false);
	let loadError = $state('');
	let attempt = $state(0);

	// Sign-in and the owner's first-password page stand alone: no session yet.
	const onLogin = $derived(
		[`${base}/login`, `${base}/setup`].includes(page.url.pathname.replace(/\/$/, ''))
	);
	// Entries come from each route's own `menu.ts` (see `$lib/menu`).
	const menu = $derived(buildMenu(routeMenus, ctx));
	const path = $derived(page.url.pathname.slice(base.length));
	const crumbs = $derived.by((): Crumb[] => {
		const entry = currentEntry(menu, path);
		const home: Crumb = { label: siteName, href: `${base}/` };
		// The home entry is the site name's own crumb.
		if (!entry || entry.href === '/') return [home];
		return [home, path === entry.href ? { label: entry.label } : { label: entry.label, href: `${base}${entry.href}` }];
	});

	const title = $derived(crumbs.length > 1 ? `${crumbs[crumbs.length - 1].label} · ${siteName}` : siteName);

	$effect(() => {
		void attempt;
		loadError = '';
		if (onLogin) {
			ready = true;
			return;
		}
		(async () => {
			try {
				const user = await me();
				const groups = (await schema()).groups;
				const all = await modules();
				const enabled = all.filter((m) => m.enabled);
				const locked = all.filter((m) => m.locked && !m.enabled).map((m) => ({ id: m.id, label: m.label }));
				const entities = enabled.flatMap((m) => m.entities);
				ctx = { groups, entities, perms: user.perms, modules: enabled.map((m) => m.id), locked };
				username = user.username;
				ready = true;
				siteInfo().then(
					(s) => {
						siteName = s.site_name || KIT.home;
						ctx = { ...ctx, controlRoom: s.control_room === true, assistant: s.assistant };
						if (s.assistant === false)
							conversations().then(
								(r) => (ctx = { ...ctx, pastChats: r.conversations.length > 0 }),
								() => {}
							);
					},
					() => {} // the frame works without it
				);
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

applyLocale();
</script>

<svelte:head><title>{title}</title></svelte:head>

<!-- Bits UI defaults floating content to dir="ltr"; the dashboard follows the chosen language. -->
<BitsConfig dir={DIR}>
	{#if onLogin}
		{@render children()}
	{:else if loadError}
		<main class="standalone"><ErrorPanel message={loadError} onretry={() => void attempt++} /></main>
	{:else if ready}
		<AppShell {menu} {path} {base} {siteName} {username} {crumbs} onsignout={signOut}>
			{@render children()}
		</AppShell>
	{/if}
</BitsConfig>
