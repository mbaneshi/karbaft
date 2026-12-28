<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { EmptyState, Link, PageHeader } from '$lib/components';
	import { Lesson } from '$lib/components/patterns';
	import { lessonById } from '$lib/lessons';
	import { closedHere } from '$lib/menu';
	import { GUIDE } from '$lib/messages/guide';
	import { session } from '$lib/session.svelte';

	const found = $derived(lessonById(page.params.id ?? ''));
	// A module's lesson is not shown where the site's currency closes the module's screen.
	const lesson = $derived(found?.needs && closedHere(session.currency, found.screen?.href ?? '') ? undefined : found);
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
