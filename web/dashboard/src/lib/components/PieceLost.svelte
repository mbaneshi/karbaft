<script lang="ts">
	import { LOST } from '$lib/messages/lost';
	import Button from './Button.svelte';

	/**
	 * A part of the program did not arrive: says so, with a way to load the page again (which asks for
	 * it anew). For whatever asks for a part of the program late and does not get it.
	 */
</script>

<div class="piece-lost" role="alert">
	<p>{LOST.piece}</p>
	<Button onclick={() => location.reload()}>{LOST.load}</Button>
</div>

<style>
	.piece-lost {
		display: grid;
		gap: var(--space-gap-stack);
		justify-items: center;
		padding: var(--space-inset-card);
		text-align: center;
	}
</style>
