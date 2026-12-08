<script lang="ts">
	import { UI } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';

	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string } = $props();

	let preview = $state(false);
</script>

<div class="field">
	<label for={id}>{label}</label>
	<div class="md-tabs">
		<button type="button" aria-pressed={!preview} onclick={() => (preview = false)}>
			{UI.markdownWrite}
		</button>
		<button type="button" aria-pressed={preview} onclick={() => (preview = true)}>
			{UI.markdownPreview}
		</button>
	</div>
	{#if preview}
		<!-- Escaped text only: the dashboard never renders user HTML. -->
		<pre class="md-preview" dir="auto">{value}</pre>
	{/if}
	<textarea
		{id}
		dir="auto"
		rows="8"
		bind:value
		hidden={preview}
		maxlength={field.maxLength}
		aria-invalid={error ? 'true' : undefined}
	></textarea>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
	textarea,
	.md-preview {
		font-family: inherit;
		width: 100%;
		box-sizing: border-box;
	}
	.md-preview {
		white-space: pre-wrap;
		margin: 0;
		padding: 0.5rem;
		border: 1px solid var(--color-border-strong);
	}
</style>
