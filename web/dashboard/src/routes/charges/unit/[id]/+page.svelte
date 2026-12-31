<script lang="ts">
	import { page } from '$app/state';
	import { getEntity } from '$lib/api/entities';
	import { ErrorPanel, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { message } from '../../logic';
	import { CHARGES } from '../../messages';
	import Account from './Account.svelte';

	/** One unit's account. From its document: the balance and the lines, no button that writes. */
	const tree = $derived(useTree('charges-unit'));
	const unit = $derived(page.params.id ?? '');
	let attempt = $state(0);
	/** The unit's name is its record's, not the account's. */
	const titleOf = (id: string, _again: number) => getEntity('charges_unit', id).then((row) => CHARGES.unit(faDigits(String(row.data.label ?? ''))));
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['charges-unit'])}
			{#await titleOf(unit, attempt)}
				<Skeleton />
			{:then title}
				<ViewTree root={fill(SCREENS['charges-unit'], { title, unitCard: unit, unitLines: unit })} reads={apiReads()} />
			{:catch e}
				<ErrorPanel message={message(e)} onretry={() => void attempt++} />
			{/await}
		{:else}
			<Account />
		{/if}
	{:catch}
		<Account />
	{/await}
{:else}
	<Account />
{/if}
