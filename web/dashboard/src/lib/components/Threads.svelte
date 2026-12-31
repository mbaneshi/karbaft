<script lang="ts">
	/**
	 * Two states drawn in warp and weft: `warp`, only the upright threads,
	 * is "nothing yet"; `torn`, a broken thread across them, is an error.
	 * Decoration: the words beside it say the state.
	 */
	let { state }: { state: 'warp' | 'torn' } = $props();
</script>

<svg class="threads" data-state={state} viewBox="0 0 48 40" width="48" height="40" aria-hidden="true" focusable="false">
	<path class="warp" d="M8 3V37M16 3V37M24 3V37M32 3V37M40 3V37" />
	{#if state === 'torn'}
		<path class="weft" d="M2 20H15q3 0 4 3l1 4M21 14l1 3q1 3 4 3h20M20 27l-2 3M20 27l2 3M21 14l-2-3M21 14l2-3" />
	{/if}
</svg>

<style>
	.threads {
		flex: none;
		fill: none;
		stroke-linecap: round;
	}
	.warp {
		stroke: var(--color-border-strong);
		stroke-width: 1.5;
	}
	.weft {
		stroke: var(--color-state-danger);
		stroke-width: 2.5;
	}
</style>
