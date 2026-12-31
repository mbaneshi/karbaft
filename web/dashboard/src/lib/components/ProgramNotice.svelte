<!-- One sentence above the page once the program under it has changed. Nothing reloads by itself:
     what a person has typed stays until they press. -->
<script lang="ts">
	import { PROGRAM } from '$lib/messages/program';
	import { program } from '$lib/program.svelte';
	import Button from './Button.svelte';
</script>

<!-- The region stands empty from the start: many screen readers say only what changes inside one that was there. -->
<div role="status">
	{#if program.changed}
		<div class="program-notice">
			<span>{PROGRAM.changed}</span>
			<Button onclick={() => location.reload()}>{PROGRAM.load}</Button>
		</div>
	{/if}
</div>

<style>
	.program-notice {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-border-strong, currentColor);
		border-radius: var(--radius-card);
	}
</style>
