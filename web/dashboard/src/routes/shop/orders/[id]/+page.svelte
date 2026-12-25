<script lang="ts">
	import { page } from '$app/state';
	import OrderView from '../../OrderView.svelte';
</script>

{#key page.params.id}
	<OrderView id={page.params.id ?? ''} />
{/key}
