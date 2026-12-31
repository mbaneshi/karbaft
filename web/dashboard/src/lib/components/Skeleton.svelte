<script lang="ts">
	/**
	 * Placeholder while content loads: each line is cloth being woven. Nothing
	 * shows for the first half second, so a short wait does not blink. Hidden
	 * from screen readers; the caller announces loading.
	 */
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
		opacity: 0;
		animation: appear 0s 0.5s forwards;
	}
	@keyframes appear {
		to {
			opacity: 1;
		}
	}
	/* the upright threads, and the weft drawn across them */
	.bar {
		display: block;
		position: relative;
		border-radius: var(--radius-control);
		background: repeating-linear-gradient(90deg, var(--color-border-strong) 0 1px, transparent 1px 0.6rem);
	}
	.bar::after {
		content: '';
		position: absolute;
		inset-block: 30%;
		inset-inline-start: 0;
		inline-size: 100%;
		background: var(--color-surface-hover);
		border-block: 1px solid var(--color-border-strong);
		animation: weave 1.8s ease-in-out infinite;
	}
	@keyframes weave {
		from {
			inline-size: 0;
		}
		80%,
		to {
			inline-size: 100%;
		}
	}
	/* a still picture: cloth half woven */
	@media (prefers-reduced-motion: reduce) {
		.bar::after {
			animation: none;
			inline-size: 60%;
		}
	}
</style>
