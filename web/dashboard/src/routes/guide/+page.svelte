<script lang="ts">
	import { base } from '$app/paths';
	import { PageHeader } from '$lib/components';
	import { LESSONS } from '$lib/lessons';
	import { GUIDE } from '$lib/messages/guide';
</script>

<PageHeader title={GUIDE.title} description={GUIDE.description} />

<ul class="lessons">
	{#each LESSONS as lesson (lesson.id)}
		<li>
			<a href="{base}/guide/{lesson.id}">{lesson.title}</a>
			<p>{lesson.answer}</p>
		</li>
	{/each}
</ul>

<style>
	.lessons {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-gap-stack);
	}
	li {
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	a {
		color: var(--color-text-brand);
		font-size: var(--font-size-lg);
	}
	p {
		margin: calc(var(--space-gap-stack) / 2) 0 0;
		color: var(--color-text-muted);
	}
</style>
