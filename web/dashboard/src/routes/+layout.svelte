<script lang="ts">
	import { setReadOnly } from '$lib/readOnly';
	import { loadBrandName } from '$lib/brand';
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
	import { MODULES } from '$lib/messages/modules';
	import type { ModuleInfo } from '$lib/types';
	import Button from '$lib/components/Button.svelte';
	import { readOnly } from '$lib/moduleState';
	import { schema } from '$lib/api/settings';
	import { conversations } from '$lib/api/agent';
	import { siteInfo } from '$lib/api/site';
	import { MONEY } from '$lib/messages/money';
	import { BitsConfig } from 'bits-ui';
	import { applyLocale, DIR } from '$lib/i18n';
	import { session } from '$lib/session.svelte';
	import AppShell from '$lib/components/frame/AppShell.svelte';
	import OwnPage from '$lib/components/frame/OwnPage.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import { colorMode } from '$lib/components/mode.svelte';
	import type { Crumb } from '$lib/components/types';
	import { allowed, buildMenu, closedHere, currentEntry, routeMenus, type MenuContext } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';

	let { children } = $props();

	colorMode.init();

	// The frame is here: what `app.html` shows for a program that never started goes away.
	$effect(() => {
		document.documentElement.dataset.up = '1';
		document.getElementById('karb-lost')?.remove();
	});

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
	/** Locked modules whose rows are still the owner's, and the one whose screen this is. */
	let readOnlyModules = $state<ModuleInfo[]>([]);
	const lockedHere = $derived.by(() => {
		const [, first, second] = path.split('/');
		return readOnlyModules.find((m) => (first === 'e' ? m.entities.some((e) => e.type === second) : m.id === first));
	});
	setReadOnly(() => !!lockedHere);
	/** Who may buy the period: the same two rights as the feature's own sheet, on a site whose wallet is open. */
	const mayRenew = $derived(['wallet:read', 'entitlement:purchase'].every((p) => allowed(ctx.perms, p)) && !closedHere(session.currency, '/wallet'));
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
				// All three at once, so the wait is one trip and not three; `me` is still judged first,
				// and nothing is drawn before it has answered.
				const asked = [me(), schema(), modules()] as const;
				for (const one of asked) one.catch(() => {});
				const user = await asked[0];
				// Answers only the groups this person may read.
				const groups = (await asked[1]).groups;
				const all = await asked[2];
				const enabled = all.filter((m) => m.enabled);
				const locked = all.filter((m) => m.locked && !m.enabled).map((m) => ({ id: m.id, label: m.label, ended: !!m.locked?.ended_at }));
				const entities = enabled.flatMap((m) => m.entities);
				// An ended period counts from its hour, before the daily job switches the module off.
				readOnlyModules = all.filter(readOnly);
				ctx = { groups, entities, perms: user.perms, modules: enabled.map((m) => m.id), locked };
				username = user.username;
				session.perms = user.perms;
				ready = true;
				loadBrandName();
				siteInfo().then(
					(s) => {
						siteName = s.site_name || KIT.home;
						session.currency = s.currency ?? '';
						ctx = { ...ctx, controlRoom: s.control_room === true, assistant: s.assistant, currency: s.currency };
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
		session.perms = [];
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
			{#if lockedHere}
				<p class="read-only" role="status">
					{lockedHere.locked?.ended_at ? MODULES.readOnlyEnded : MODULES.readOnlyLocked}
					{#if mayRenew}
						<Button variant="secondary" onclick={() => void goto(`${base}/modules?unlock=${lockedHere.id}`)}>{lockedHere.locked?.ended_at ? MODULES.renew : MODULES.unlock}</Button>
					{/if}
				</p>
			{/if}
			{#if closedHere(session.currency, path)}
				<p class="read-only" role="status">{MONEY.closed}</p>
			{:else}
				<OwnPage>{@render children()}</OwnPage>
			{/if}
		</AppShell>
	{/if}
</BitsConfig>

<style>
	.read-only {
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-radius: var(--radius-card);
	}
</style>
