<script lang="ts">
	import { base } from '$app/paths';
	import type { Lesson } from '$lib/lessons/types';
	import { GUIDE } from '$lib/messages/guide';
	import Link from '../Link.svelte';

	/** One plain-language lesson (#202): the question, its answer, a comparison, steps, who does what, the words, optional media and a link to the real screen. */
	let { lesson }: { lesson: Lesson } = $props();

	/** A moving picture does not start by itself when the device asks for less motion. */
	const reduced = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
</script>

<article class="lesson">
	<h1 class="title">{lesson.title}</h1>
	<p class="answer">{lesson.answer}</p>
	<p class="comparison">{lesson.comparison}</p>

	{#if lesson.media}
		<figure>
			{#if lesson.media.kind === 'video'}
				<!-- svelte-ignore a11y_media_has_caption -->
				{#if reduced}
					<video src={lesson.media.src} aria-label={lesson.media.alt} controls preload="metadata"></video>
				{:else}
					<video src={lesson.media.src} aria-label={lesson.media.alt} autoplay muted loop playsinline preload="metadata"></video>
				{/if}
			{:else}
				<img src={lesson.media.src} alt={lesson.media.alt} />
			{/if}
		</figure>
	{/if}

	<h2>{GUIDE.steps}</h2>
	<ol class="steps">
		{#each lesson.steps as step}<li>{step}</li>{/each}
	</ol>

	<div class="split">
		<section>
			<h2>{GUIDE.yours}</h2>
			<ul>
				{#each lesson.yours as line}<li>{line}</li>{/each}
			</ul>
		</section>
		<section>
			<h2>{GUIDE.ours}</h2>
			<ul>
				{#each lesson.ours as line}<li>{line}</li>{/each}
			</ul>
		</section>
	</div>

	<h2>{GUIDE.words}</h2>
	<dl>
		{#each lesson.words as w}
			<dt>{w.term}</dt>
			<dd>{w.meaning}</dd>
		{/each}
	</dl>

	{#if lesson.screen}
		<p class="screen"><Link href="{base}{lesson.screen.href}">{GUIDE.goTo(lesson.screen.label)}</Link></p>
	{/if}
</article>

<style>
	.lesson {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	.title {
		margin: 0;
		font-size: var(--font-size-xl);
		color: var(--color-text-brand);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	p,
	ol,
	ul,
	dl,
	dd,
	figure {
		margin: 0;
	}
	.answer {
		font-size: var(--font-size-lg);
	}
	.comparison {
		color: var(--color-text-muted);
	}
	figure img,
	figure video {
		display: block;
		max-inline-size: 100%;
		block-size: auto;
	}
	.split {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
		gap: var(--space-gap-stack);
	}
	dt {
		font-weight: 600;
	}
	dd {
		color: var(--color-text-muted);
		margin-block-end: 0.5rem;
	}
</style>
