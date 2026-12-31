<script lang="ts">
	import { draws, SCREENS, useTree } from '$lib/screens';
	import Lists from './Lists.svelte';
	import Rent from './Rent.svelte';

	/** The month: expected, received, who still owes. */
	const tree = useTree('charges-overview') && draws(SCREENS['charges-overview']);
</script>

{#if tree}
	<Lists screen="charges-overview" />
{:else}
	<Rent shows="month" />
{/if}
