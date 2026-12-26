<script lang="ts">
	import { TextField } from '$lib/components';
	import { money, rials } from './logic';

	/** An amount in toman, with its digits grouped under the field as it is typed. */
	let { id, label, value = $bindable('') }: { id: string; label: string; value?: string } = $props();
	const read = $derived(rials(value));
</script>

<TextField {id} {label} bind:value inputmode="numeric" dir="ltr" hint={read ? money(read) : undefined} />
