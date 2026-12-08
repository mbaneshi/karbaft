<script lang="ts">
	import type { Snippet } from 'svelte';
	import { me } from '$lib/api/auth';
	import { ErrorPanel } from '$lib/components';
	import { allowed } from '$lib/menu';

	/** The gallery is for `kit:view` holders only (as `/dev-kit`). */
	let { children }: { children: Snippet } = $props();
	let permitted = $state<boolean | null>(null);
	$effect(() => {
		me().then(
			(u) => (permitted = allowed(u.perms, 'kit:view')),
			() => (permitted = false)
		);
	});
</script>

{#if permitted === false}
	<ErrorPanel title="دسترسی ندارید" message="این صفحه فقط برای مدیر سایت است." />
{:else if permitted}
	{@render children()}
{/if}
