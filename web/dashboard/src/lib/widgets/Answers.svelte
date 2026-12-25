<script lang="ts">
	/**
	 * What a visitor answered to the form's own questions (`x-widget: answers`):
	 * read, never edited. Each line keeps the question as it read that day.
	 */
	let { id, label, value = $bindable() }: { id: string; label: string; value: unknown } = $props();

	const answers = $derived((Array.isArray(value) ? value : []) as { label: string; value: string }[]);
</script>

{#if answers.length}
	<section class="answers" {id} aria-labelledby="{id}-l">
		<h3 id="{id}-l">{label}</h3>
		<dl>
			{#each answers as a, i (i)}
				<div>
					<dt>{a.label}</dt>
					<dd dir="auto">{a.value}</dd>
				</div>
			{/each}
		</dl>
	</section>
{/if}

<style>
	.answers {
		margin-block-end: var(--space-gap-stack);
		min-inline-size: 0;
	}
	h3 {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	dl {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin: 0;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	dt {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}
</style>
