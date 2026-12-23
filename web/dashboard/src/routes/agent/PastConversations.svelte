<script lang="ts">
	import { onMount } from 'svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { conversations } from '$lib/api/agent';
	import { Button, Skeleton } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { AGENT } from '$lib/messages/agent';
	import type { ConversationSummary } from '$lib/types';

	/**
	 * The person's own newest conversations: what was first typed, and when the
	 * last message was. Titles are what a person typed, drawn as text only.
	 */
	let {
		current = null,
		busy = false,
		onpick
	}: {
		/** The conversation on screen, marked in the list. */
		current?: string | null;
		busy?: boolean;
		onpick: (id: string) => void;
	} = $props();

	let list = $state<ConversationSummary[] | null>(null);
	let failure = $state('');

	async function load() {
		failure = '';
		try {
			list = (await conversations()).conversations;
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	onMount(load);
</script>

{#if failure}
	<p class="error" role="alert">{failure}</p>
	<Button onclick={load}>{AGENT.retry}</Button>
{:else if !list}
	<Skeleton />
{:else if list.length === 0}
	<p class="note">{AGENT.noPast}</p>
{:else}
	<ul>
		{#each list as c (c.id)}
			<li>
				<button type="button" disabled={busy} aria-current={c.id === current ? 'true' : undefined} onclick={() => onpick(c.id)}>
					<span class="title" dir="auto">{c.title || AGENT.untitled}</span>
					<span class="when">{jalali(c.updated_at)}</span>
				</button>
			</li>
		{/each}
	</ul>
	<p class="note">{AGENT.pastKept}</p>
{/if}

<style>
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	button {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		inline-size: 100%;
		min-block-size: var(--size-touch);
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		color: inherit;
		font: inherit;
		text-align: start;
		cursor: pointer;
		overflow-wrap: anywhere;
	}
	button[aria-current] {
		border-color: var(--color-accent-default);
	}
	button:disabled {
		cursor: default;
		opacity: 0.6;
	}
	.when,
	.note {
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
