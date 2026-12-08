<script lang="ts">
	/**
	 * The bidi rule (FD-27, #108): a Latin identifier, code, table name or a
	 * number with Latin punctuation inside Persian text is isolated and set
	 * left-to-right, so neutral characters (`_ - . / :`) stay where they are
	 * (`_sqlx_migrations`, not `sqlx_migrations_`). `code` sets it in the
	 * monospace face.
	 */
	let { text, code = false }: { text: string; code?: boolean } = $props();
</script>

{#if code}<code class="ltr"><bdi dir="ltr">{text}</bdi></code>{:else}<bdi class="ltr" dir="ltr">{text}</bdi>{/if}

<style>
	.ltr {
		unicode-bidi: isolate;
	}
	code.ltr {
		font-family: ui-monospace, monospace;
		font-size: var(--font-size-sm);
	}
</style>
