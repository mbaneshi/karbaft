<script lang="ts">
	import type { Snippet } from 'svelte';

	/** Views in equal columns (UI primitives stage 6b-1): `card` is Bazdid's totals, four across a wide screen and two on a phone. */
	let {
		gap = 'm',
		min = 'card',
		children
	}: {
		gap?: 's' | 'm' | 'l';
		min?: 'card' | 'wide';
		children?: Snippet;
	} = $props();
</script>

<div class="view-grid gap-{gap} min-{min}">
	{@render children?.()}
</div>

<style>
	.view-grid {
		display: grid;
	}
	.min-card {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
	}
	.min-wide {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
	}
	.gap-s {
		gap: var(--space-gap-inline);
	}
	.gap-m {
		gap: var(--space-gap-stack);
	}
	.gap-l {
		gap: var(--space-gap-section);
	}
</style>
