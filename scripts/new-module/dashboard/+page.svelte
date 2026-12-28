<script lang="ts">
	import { listEntities } from '$lib/api/entities';
	import { PageHeader } from '$lib/components';
	import type { EntityRow } from '$lib/types';
	import { TOYBOX as T } from './messages';

	let rows = $state<EntityRow[]>([]);
	$effect(() => {
		listEntities('toy_note').then(
			(r) => (rows = r.items),
			() => (rows = [])
		);
	});
</script>

<PageHeader title={T.title} description={T.empty} />
<ul>
	{#each rows as r (r.id)}<li>{r.id}</li>{/each}
</ul>
