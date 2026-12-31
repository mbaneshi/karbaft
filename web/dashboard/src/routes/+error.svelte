<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import Link from '$lib/components/Link.svelte';
	import PieceLost from '$lib/components/PieceLost.svelte';
	import { LOST } from '$lib/messages/lost';
</script>

<!-- The dashboard has no server loads: a 404 is an unknown address, anything else a part that did not arrive. -->
{#if page.status === 404}
	<div class="unknown" role="alert">
		<p>{LOST.unknown}</p>
		<Link href="{base}/">{LOST.home}</Link>
	</div>
{:else}
	<PieceLost />
{/if}

<style>
	.unknown {
		display: grid;
		gap: var(--space-gap-stack);
		justify-items: center;
		padding: var(--space-inset-card);
		text-align: center;
	}
</style>
