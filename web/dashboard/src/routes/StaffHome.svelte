<script lang="ts">
	import { base } from '$app/paths';
	import { Link, PageHeader } from '$lib/components';
	import { homePlaces } from '$lib/homePlaces';
	import { allowed } from '$lib/menu';
	import { COLLEAGUES as T } from '$lib/messages/colleagues';

	/** The home of a narrower role: its own work, and nothing about the site. */
	let { perms }: { perms: string[] } = $props();

</script>

<PageHeader title={T.home.title} description={T.home.intro} />

<ul>
	{#each homePlaces.filter((p) => allowed(perms, p.permission)) as p (p.href)}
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
