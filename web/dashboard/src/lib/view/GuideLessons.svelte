<script lang="ts">
	import { base } from '$app/paths';
	import { modules } from '$lib/api/modules';
	import { LESSONS, type Lesson } from '$lib/lessons';
	import { closedHere } from '$lib/menu';
	import { GUIDE } from '$lib/messages/guide';
	import { session } from '$lib/session.svelte';

	/** A whole piece: every lesson this site has, each a link to it. The page's own drawing, moved here. */
	let { load = modules }: { load?: typeof modules } = $props();

	/** Record types of the modules that are on; a module's lesson waits for its own. */
	let on = $state<string[]>([]);
	$effect(() => {
		void load().then(
			(list) => (on = list.filter((m) => m.enabled).flatMap((m) => m.entities.map((e) => e.type))),
			() => (on = [])
		);
	});
	/** As in the menu: never on a currency the module's screen cannot handle, nor while it is unknown. */
	const opens = (l: Lesson) => !l.needs || (on.includes(l.needs) && !!session.currency && !closedHere(session.currency, l.screen?.href ?? ''));
	const lessons = $derived(LESSONS.filter(opens));
</script>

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
