<script lang="ts">
	import type { Snippet } from 'svelte';
	import AccountMenu from './AccountMenu.svelte';
	import Breadcrumbs from './Breadcrumbs.svelte';
	import CommandBar from './CommandBar.svelte';
	import ModeToggle from './ModeToggle.svelte';
	import SideNav from './SideNav.svelte';
	import { navSections } from './navSections.svelte';
	import VersionIndicator from './VersionIndicator.svelte';
	import Icon from '../Icon.svelte';
	import Sheet from '../Sheet.svelte';
	import Toaster from '../Toaster.svelte';
	import type { Crumb } from '../types';
	import { groupMenu, type MenuEntry } from '$lib/menu';
	import { KIT } from '$lib/messages/kit';
	import { SHELL } from '$lib/messages/shell';

	/**
	 * The dashboard frame: top bar, side menu (a drawer under 768 px),
	 * breadcrumbs, the page, footer with the running version, and the
	 * toast region. Screens render inside `children`.
	 */
	let {
		menu,
		path,
		base,
		siteName,
		username,
		crumbs,
		onsignout,
		children
	}: {
		menu: MenuEntry[];
		path: string;
		base: string;
		siteName: string;
		username: string;
		crumbs: Crumb[];
		onsignout: () => void;
		children: Snippet;
	} = $props();

	let drawer = $state(false);
</script>

<div class="app" class:rail={navSections.rail}>
	<a class="skip" href="#main">{KIT.skipToContent}</a>
	<header class="topbar">
		<button type="button" class="kit-icon-btn drawer-btn" aria-label={KIT.openMenu} aria-expanded={drawer} onclick={() => (drawer = true)}>
			<Icon name="menu" />
		</button>
		<a class="brand" href="{base}/" title={siteName}><span>{siteName}</span></a>
		<span class="spacer"></span>
		<CommandBar sections={groupMenu(menu)} {base} />
		<ModeToggle />
		<AccountMenu {username} accountHref="{base}/account" {onsignout} />
	</header>

	<aside class="sidebar">
		<div class="rail-toggle">
			<button
				type="button"
				class="kit-icon-btn"
				aria-label={navSections.rail ? SHELL.expand : SHELL.collapse}
				aria-expanded={!navSections.rail}
				onclick={() => navSections.setRail(!navSections.rail)}
			>
				<Icon name={navSections.rail ? 'chevron-end' : 'chevron-start'} />
			</button>
		</div>
		<SideNav items={menu} {path} {base} label={SHELL.menu} rail={navSections.rail} />
	</aside>

	<Sheet bind:open={drawer} side="start" title={SHELL.menu} hideTitle>
		<SideNav items={menu} {path} {base} label={SHELL.menu} tips={false} onnavigate={() => (drawer = false)} />
	</Sheet>

	<div class="content">
		<Breadcrumbs items={crumbs} />
		<main id="main" tabindex="-1">{@render children()}</main>
		<footer class="footer">
			<span>{KIT.footer}</span>
			<VersionIndicator />
		</footer>
	</div>
	<Toaster />
</div>

<style>
	.app {
		/* The one place the width of a page is decided. A screen that needs less says so with a
		   measure (a form, a column of text); only a screen that needs more (the page editor)
		   overrides the page width itself. */
		--size-page: 80rem;
		--size-measure-form: 40rem;
		--size-measure-wide: 48rem;
		--size-measure-text: 60rem;
		display: grid;
		grid-template-columns: var(--size-sidebar) minmax(0, 1fr);
		grid-template-rows: var(--size-topbar) 1fr;
		grid-template-areas: 'topbar topbar' 'sidebar content';
		min-block-size: 100dvh;
	}
	.skip {
		position: absolute;
		inset-inline-start: 0.5rem;
		inset-block-start: -10rem;
		z-index: var(--z-toast);
		padding: 0.75rem 1rem;
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		border-radius: var(--radius-control);
	}
	.skip:focus {
		inset-block-start: 0.5rem;
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	.topbar {
		grid-area: topbar;
		position: sticky;
		inset-block-start: 0;
		z-index: var(--z-sticky);
		display: flex;
		align-items: center;
		gap: var(--space-gap-inline);
		padding-inline: 0.5rem 1rem;
		background: var(--color-surface-raised);
		border-block-end: 1px solid var(--color-border-default);
	}
	.brand {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 0.5rem;
		font-weight: 700;
		font-size: var(--font-size-lg);
		color: var(--color-text-brand);
		text-decoration: none;
		border-radius: var(--radius-control);
		min-inline-size: 0;
	}
	/* The text clips itself: a flex box would cut a long name without the "…". */
	.brand span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.brand:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	.spacer {
		flex: 1;
	}
	.drawer-btn {
		display: none;
	}
	.sidebar {
		grid-area: sidebar;
		position: sticky;
		inset-block-start: var(--size-topbar);
		align-self: start;
		max-block-size: calc(100dvh - var(--size-topbar));
		overflow-y: auto;
		background: var(--color-surface-raised);
		border-inline-end: 1px solid var(--color-border-default);
		min-block-size: calc(100dvh - var(--size-topbar));
	}
	/* Icon-only rail (polish note 66): an icon button plus the nav's padding. */
	.app.rail {
		grid-template-columns: calc(var(--size-touch) + 1.5rem) minmax(0, 1fr);
	}
	.rail-toggle {
		display: flex;
		justify-content: flex-end;
		padding: 0.25rem 0.5rem 0;
	}
	.rail .rail-toggle {
		justify-content: center;
		padding-inline: 0;
	}
	.content {
		grid-area: content;
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		padding: 0.5rem var(--space-inset-page) 0;
	}
	main {
		flex: 1;
		inline-size: 100%;
		max-inline-size: var(--size-page);
		margin-inline: auto;
		padding-block-end: var(--space-inset-page);
	}
	/* Long text keeps a readable line however wide the page is. */
	main :global(:where(p)) {
		max-inline-size: var(--size-measure-text);
	}
	main:focus {
		outline: none;
	}
	.footer {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: 1rem;
		border-block-start: 1px solid var(--color-border-default);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}

	@media (max-width: 47.99rem) {
		.app,
		.app.rail {
			grid-template-columns: minmax(0, 1fr);
			grid-template-areas: 'topbar' 'content';
		}
		.sidebar {
			display: none;
		}
		.drawer-btn {
			display: inline-grid;
		}
		.content {
			padding-inline: 1rem;
		}
	}
</style>
