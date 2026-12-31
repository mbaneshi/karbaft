<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ChargesSetup from '$lib/view/ChargesSetup.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { CHARGES } from '../messages';

	const doc = SCREENS['charges-setup'];
	const tree = useTree('charges-setup') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<PageHeader title={CHARGES.setup} />
	<ChargesSetup />
{/if}
