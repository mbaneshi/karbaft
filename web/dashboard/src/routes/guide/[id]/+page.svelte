<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { EmptyState, Link, PageHeader } from '$lib/components';
	import { Lesson } from '$lib/components/patterns';
	import { lessonById } from '$lib/lessons';
	import { GUIDE } from '$lib/messages/guide';

	const lesson = $derived(lessonById(page.params.id ?? ''));
</script>

{#if lesson}
	<Lesson {lesson} host={page.url.host} />
	<p class="back"><Link href="{base}/guide">{GUIDE.back}</Link></p>
{:else}
	<PageHeader title={GUIDE.title} />
	<EmptyState title={GUIDE.notFound}>
		{#snippet action()}<Link href="{base}/guide">{GUIDE.back}</Link>{/snippet}
	</EmptyState>
{/if}

<style>
	.back {
		margin-block-start: var(--space-gap-stack);
	}
</style>
