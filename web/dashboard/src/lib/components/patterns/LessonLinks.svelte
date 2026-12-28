<script lang="ts">
	import { base } from '$app/paths';
	import { lessonById } from '$lib/lessons';
	import type { LessonId } from '$lib/lessons';
	import { GUIDE } from '$lib/messages/guide';

	/**
	 * Links from a screen to the plain-language lessons that explain it (#202).
	 * One lesson reads «این چیست؟»; several read their short names after «راهنما:».
	 * An empty list draws nothing.
	 */
	let { ids }: { ids: LessonId[] } = $props();

	const lessons = $derived(ids.flatMap((id) => lessonById(id) ?? []));
</script>

{#if lessons.length === 1}
	<a class="link" href="{base}/guide/{lessons[0].id}">{GUIDE.whatIsThis}</a>
{:else if lessons.length > 1}
	<span class="links">
		<span class="label">{GUIDE.helpLabel}</span>
		{#each lessons as l (l.id)}
			<a class="link" href="{base}/guide/{l.id}">{l.short}</a>
		{/each}
	</span>
{/if}

<style>
	.links {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: calc(var(--space-gap-stack) / 2) var(--space-gap-inline);
	}
	.label {
		color: var(--color-text-muted);
	}
	.link {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		text-decoration: none;
	}
	.link:hover {
		background: var(--color-surface-hover);
	}
	.link:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
