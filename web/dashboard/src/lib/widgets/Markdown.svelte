<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Field from '$lib/components/Field.svelte';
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

<Field {id} {label} {error}>
	{#snippet control(c)}
		<div class="md-tabs">
			<Button variant={preview ? 'quiet' : 'secondary'} aria-pressed={!preview} onclick={() => (preview = false)}>
				{UI.markdownWrite}
			</Button>
			<Button variant={preview ? 'secondary' : 'quiet'} aria-pressed={preview} onclick={() => (preview = true)}>
				{UI.markdownPreview}
			</Button>
		</div>
		{#if preview}
			<!-- Escaped text only: the dashboard never renders user HTML. -->
			<pre class="md-preview" dir="auto">{value}</pre>
		{/if}
		<textarea
			id={c.id}
			class="kit-input"
			dir="auto"
			rows="8"
			bind:value
			hidden={preview}
			maxlength={field.maxLength}
			aria-describedby={c.describedby}
			aria-invalid={c.invalid || undefined}
		></textarea>
	{/snippet}
</Field>

<style>
	.md-tabs {
		display: flex;
		gap: 0.25rem;
	}
	textarea.kit-input {
		padding-block: 0.5rem;
		resize: vertical;
		line-height: 1.7;
	}
	textarea[hidden] {
		display: none;
	}
	.md-preview {
		font-family: inherit;
		white-space: pre-wrap;
		margin: 0;
		padding: 0.5rem 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-sunken);
		min-block-size: var(--size-touch);
	}
</style>
