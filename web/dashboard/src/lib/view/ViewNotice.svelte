<script lang="ts">
	/** One sentence a page says about itself; the colour of its edge is how much it matters. */
	let { text, tone }: { text: string; tone: 'info' | 'success' | 'warning' | 'danger' } = $props();
</script>

<p class="notice" data-tone={tone} role="note">{text}</p>

<style>
	.notice {
		--tone: var(--color-state-info);
		margin-block: 0 var(--space-gap-stack);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-inline-start: 0.25rem solid var(--tone);
		border-radius: var(--radius-card);
	}
	.notice[data-tone='success'] {
		--tone: var(--color-state-success);
	}
	.notice[data-tone='warning'] {
		--tone: var(--color-state-warning);
	}
	.notice[data-tone='danger'] {
		--tone: var(--color-state-danger);
	}
</style>
