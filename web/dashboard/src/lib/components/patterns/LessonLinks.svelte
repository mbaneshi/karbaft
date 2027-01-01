<script lang="ts">
	import { base } from '$app/paths';
	import FramedLink from '../FramedLink.svelte';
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
	<FramedLink href="{base}/guide/{lessons[0].id}">{GUIDE.whatIsThis}</FramedLink>
{:else if lessons.length > 1}
	<span class="links">
		<span class="label">{GUIDE.helpLabel}</span>
		{#each lessons as l (l.id)}
			<FramedLink href="{base}/guide/{l.id}">{l.short}</FramedLink>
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
</style>
