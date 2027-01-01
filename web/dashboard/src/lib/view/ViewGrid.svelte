<script lang="ts">
	import type { Snippet } from 'svelte';

	/**
	 * Views in equal columns, as many as fit (UI primitives stage 6b-1): `card`
	 * is Bazdid's totals, at least 9.5rem each. With a `label` the grid sits in
	 * a section named by a visually hidden heading (stage 6b-2), so a screen
	 * reader finds the group by its name; without one the grid stands alone.
	 */
	let {
		gap = 'm',
		min = 'card',
		label,
		children
	}: {
		gap?: 's' | 'm' | 'l' | 'xl';
		min?: 'card' | 'figure' | 'wide' | 'chart';
		/** The group's name for assistive technology; nothing is drawn. */
		label?: string;
		children?: Snippet;
	} = $props();

	const uid = $props.id();
</script>

{#snippet grid()}
	<div class="view-grid gap-{gap} min-{min}" data-cards>
		{@render children?.()}
	</div>
{/snippet}

{#if label}
	<section aria-labelledby="{uid}-label">
		<h2 id="{uid}-label" class="kit-visually-hidden">{label}</h2>
		{@render grid()}
	</section>
{:else}
	{@render grid()}
{/if}

<style>
	.view-grid {
		display: grid;
	}
	/* None of its views has a value yet: no gap is left for them. */
	.view-grid:empty {
		display: none;
	}
	.min-card {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
	}
	.min-figure {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
	}
	.min-wide {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
	}
	.min-chart {
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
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
	.gap-xl {
		gap: calc(var(--space-gap-stack) * 2);
	}
</style>
