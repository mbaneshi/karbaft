<script lang="ts">
	/** Placeholder while content loads. Hidden from screen readers; the caller announces loading. */
	let { lines = 3, height = '1rem', width }: { lines?: number; height?: string; width?: string } = $props();
</script>

<div class="skeleton" aria-hidden="true">
	{#each Array.from({ length: lines }, (_, i) => i) as i (i)}
		<span class="bar" style:block-size={height} style:inline-size={width ?? (i === lines - 1 && lines > 1 ? '60%' : '100%')}></span>
	{/each}
</div>

<style>
	.skeleton {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	.bar {
		display: block;
		border-radius: var(--radius-control);
		background: linear-gradient(
			90deg,
			var(--kit-color-surface-sunken) 0%,
			var(--kit-color-surface-hover) 50%,
			var(--kit-color-surface-sunken) 100%
		);
		background-size: 200% 100%;
		animation: shimmer 1.4s ease-in-out infinite;
	}
	@keyframes shimmer {
		from {
			background-position: 100% 0;
		}
		to {
			background-position: -100% 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.bar {
			animation: none;
		}
	}
</style>
