<script lang="ts">
	import '../app.css';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { logout, me, Problem, schema } from '$lib/api';
	import type { Group } from '$lib/types';

	let { children } = $props();

	let groups = $state<Group[]>([]);
	let ready = $state(false);

	const onLogin = $derived(page.url.pathname.replace(/\/$/, '') === `${base}/login`);

	$effect(() => {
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
				else throw e;
			}
		})();
	});

	async function signOut() {
		await logout();
		groups = [];
		ready = false;
		await goto(`${base}/login`);
	}
</script>

{#if onLogin}
	{@render children()}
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
