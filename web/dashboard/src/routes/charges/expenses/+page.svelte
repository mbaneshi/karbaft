<script lang="ts">
	import { draws, SCREENS, useTree } from '$lib/screens';
	import Lists from '../Lists.svelte';
	import Rent from '../Rent.svelte';

	/** The building's expenses. */
	const tree = useTree('charges-expenses') && draws(SCREENS['charges-expenses']);
</script>

{#if tree}
	<Lists screen="charges-expenses" />
{:else}
	<Rent shows="expenses" />
{/if}
