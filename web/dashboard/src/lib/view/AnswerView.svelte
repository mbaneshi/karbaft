<script lang="ts">
	import { onMount } from 'svelte';
	import type { ViewNode } from '$lib/api/views';
	import Button from '$lib/components/Button.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { AGENT } from '$lib/messages/agent';
	import { KIT } from '$lib/messages/kit';
	import { loadAnswer, readOnly, type Loaded } from './answer';
	import { apiReads } from './apiReads';
	import type { ReadProvider } from './reads';
	import ViewTree from './ViewTree.svelte';

	/**
	 * The frame of an answer's view (catalog pattern `answer-view`, UI
	 * primitives stage 6b-3): a view tree a reply of the assistant carries,
	 * drawn under the reply. The frame reads each distinct read of the tree
	 * once, as the signed-in person, and shows one waiting state, one failed
	 * state with a retry and one empty state for the whole view. What it
	 * hands the tree is read only: nothing in an answer runs a command, opens
	 * a record for editing or reveals a masked cell. A view that is not open
	 * reads nothing until the person asks for it.
	 */
	let {
		root,
		reads = apiReads(),
		open = true,
		label = AGENT.viewLabel
	}: {
		/** The view tree: a root of type `view`. */
		root: ViewNode;
		/** Where the facts come from; the routes of the API by default. */
		reads?: ReadProvider;
		/** False: a button, and the view reads when it is pressed. */
		open?: boolean;
		/** The accessible name of the region (unique when a screen shows several). */
		label?: string;
	} = $props();

	// `open` seeds the state once: a view that was drawn stays drawn.
	// svelte-ignore state_referenced_locally
	let shown = $state(open);
	let loaded = $state<Loaded | null>(null);
	let asked = 0;

	async function load() {
		const mine = ++asked;
		loaded = null;
		const got = await loadAnswer(root, readOnly(reads));
		if (mine === asked) loaded = got;
	}

	function show() {
		shown = true;
		void load();
	}

	onMount(() => {
		if (shown) void load();
	});
</script>

<section class="answer-view" aria-label={label}>
	{#if !shown}
		<div class="closed">
			<Button onclick={show}>{AGENT.viewShow}</Button>
			<p class="note">{AGENT.viewOlder}</p>
		</div>
	{:else if !loaded}
		<div class="waiting" aria-busy="true" role="status">
			<span class="kit-visually-hidden">{KIT.loading}</span>
			<Skeleton lines={4} />
		</div>
	{:else if loaded.state === 'failed'}
		<ErrorPanel message={loaded.message} onretry={load} />
	{:else if loaded.empty}
		<EmptyState title={AGENT.viewEmptyTitle} text={AGENT.viewEmptyText} />
	{:else}
		<svelte:boundary>
			<div class="drawn">
				<ViewTree {root} refusals="in-place" reads={loaded.reads} />
			</div>
			<p class="note">{AGENT.viewNow}</p>
			{#snippet failed()}
				<ErrorPanel message={AGENT.viewFailed} onretry={load} />
			{/snippet}
		</svelte:boundary>
	{/if}
</section>

<style>
	.answer-view {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.closed {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
	}
	.drawn {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
