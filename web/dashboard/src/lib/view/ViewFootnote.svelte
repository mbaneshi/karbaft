<script lang="ts">
	/** A short note under a screen's content, in small muted text. */
	let { text }: { text: string } = $props();
</script>

<p class="footnote">{text}</p>

<style>
	.footnote {
		margin-block-start: calc(var(--space-gap-stack) * 2);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
