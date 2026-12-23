<script lang="ts">
	import { base } from '$app/paths';
	import { Link, PageHeader } from '$lib/components';
	import { allowed } from '$lib/menu';
	import { COLLEAGUES as T } from '$lib/messages/colleagues';

	/** The home of a narrower role: its own work, and nothing about the site. */
	let { perms }: { perms: string[] } = $props();

	const places = [
		{ href: '/inbox', label: T.home.inbox },
		{ href: '/e/lead', label: T.home.requests, permission: 'lead:read' },
		{ href: '/shop/orders', label: T.home.orders, permission: 'shop_order:read' },
		{ href: '/appointments', label: T.home.appointments, permission: 'booking:read' },
		{ href: '/e/page', label: T.home.pages, permission: 'page:read' },
		{ href: '/e/post', label: T.home.posts, permission: 'post:read' },
		{ href: '/files', label: T.home.files, permission: 'storage:read' }
	];
</script>

<PageHeader title={T.home.title} description={T.home.intro} />

<ul>
	{#each places.filter((p) => allowed(perms, p.permission)) as p (p.href)}
		<li><Link href="{base}{p.href}">{p.label}</Link></li>
	{/each}
</ul>

<style>
	ul {
		list-style: none;
		padding: 0;
		display: grid;
		gap: var(--space-gap-stack);
	}
</style>
