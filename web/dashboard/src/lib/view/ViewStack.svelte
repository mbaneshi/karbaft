<script lang="ts">
	import type { Snippet } from 'svelte';

	/** Views under each other, or side by side from the tablet screen up (UI primitives stage 6b-1). */
	let {
		gap = 'm',
		direction = 'column',
		children
	}: {
		gap?: 's' | 'm' | 'l';
		direction?: 'column' | 'row-from-tablet';
		children?: Snippet;
	} = $props();
</script>

<div class="view-stack gap-{gap}" class:row-from-tablet={direction === 'row-from-tablet'}>
	{@render children?.()}
</div>

<style>
	.view-stack {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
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
	@media (min-width: 48rem) {
		.row-from-tablet {
			flex-direction: row;
		}
		.row-from-tablet > :global(*) {
			flex: 1 1 0;
			min-inline-size: 0;
		}
	}
</style>
