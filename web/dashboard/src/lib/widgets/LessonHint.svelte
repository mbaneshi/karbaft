<script lang="ts">
	import { LOCALE } from '$lib/i18n';
	import { base } from '$app/paths';
	import { lessonById, type LessonId } from '$lib/lessons';
	import { GUIDE } from '$lib/messages/guide';

	/**
	 * A small «؟» next to a word the editor uses (section, block, layout); it opens the Guide lesson
	 * that explains it (#457). An id that names no lesson draws nothing.
	 */
	let { id }: { id: LessonId } = $props();
	const lesson = $derived(lessonById(id));
</script>

{#if lesson}
	<a class="hint" href="{base}/guide/{lesson.id}" aria-label={GUIDE.hintLabel(lesson.short)} title={GUIDE.hintLabel(lesson.short)}>{LOCALE === 'en' ? '?' : '؟'}</a>
{/if}

<style>
	.hint {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-inline-size: var(--size-touch);
		min-block-size: var(--size-touch);
		color: var(--color-text-brand);
		font-weight: 700;
		text-decoration: none;
	}
	.hint:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
