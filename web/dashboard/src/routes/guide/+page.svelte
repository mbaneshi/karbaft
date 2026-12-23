<script lang="ts">
	import { base } from '$app/paths';
	import { modules } from '$lib/api/modules';
	import { PageHeader } from '$lib/components';
	import { LESSONS } from '$lib/lessons';
	import { GUIDE } from '$lib/messages/guide';

	/** Record types of the modules that are on; a module's lesson waits for its own. */
	let on = $state<string[]>([]);
	$effect(() => {
		void modules().then(
			(list) => (on = list.filter((m) => m.enabled).flatMap((m) => m.entities.map((e) => e.type))),
			() => (on = [])
		);
	});
	const lessons = $derived(LESSONS.filter((l) => !l.needs || on.includes(l.needs)));
</script>

<PageHeader title={GUIDE.title} description={GUIDE.description} />

<ul class="lessons">
	{#each lessons as lesson (lesson.id)}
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
