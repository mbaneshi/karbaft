<script lang="ts">
	import { base } from '$app/paths';
	import { Button, Link, PageHeader } from '$lib/components';
	import { HOME } from '$lib/messages/home';
	import { fill, SCREENS } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';

	/**
	 * The operator home (#804, step 1): the frame only. The content is the
	 * screen document `operator-home`, drawn by `ViewTree`; each block reads
	 * for itself through `apiReads` and draws its own waiting and failed
	 * state, so one read that fails never blanks the other three. Whoever
	 * mounts this has passed the gate (`./gate`): nothing here asks who the
	 * person is. «تازه‌سازی» draws the tree anew, so each read is asked again.
	 */
	const root = fill(SCREENS['operator-home']);
	let attempt = $state(0);
</script>

<PageHeader title={HOME.title} description={HOME.intro}>
	{#snippet actions()}
		<span class="site-status"><Link href="{base}/overview">{HOME.siteStatus}</Link></span>
		<Button onclick={() => attempt++}>{HOME.refresh}</Button>
	{/snippet}
</PageHeader>

{#key attempt}
	<ViewTree {root} reads={apiReads()} />
{/key}

<style>
	/* A control beside a button, not a word in a sentence: as tall as the button. */
	.site-status :global(a) {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
</style>
