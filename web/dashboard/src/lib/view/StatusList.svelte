<script lang="ts">
	import Badge from '$lib/components/Badge.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import { HOME } from '$lib/messages/home';
	import type { StatusRow } from './operatorItems';

	/**
	 * A short list of rows, each with a name, a second line, a state and a
	 * time (#804): what waits for a decision, the hosts and sites, the site
	 * requests in progress. Only the first `limit` rows show; the rest is a
	 * count. Every value is drawn as text. The empty state shows only when
	 * there is no row and no note, so a list that is partly missing never
	 * says that nothing is there.
	 */
	let {
		entries,
		count,
		note = null,
		limit = 5,
		emptyTitle,
		emptyText
	}: {
		entries: StatusRow[];
		/** How many there are in all; the rows given when left out. */
		count?: number;
		/** A line under the rows, e.g. that part of the list could not be read. */
		note?: string | null;
		limit?: number;
		emptyTitle: string;
		emptyText?: string;
	} = $props();

	const shown = $derived(entries.slice(0, Math.max(1, limit)));
	const rest = $derived(Math.max(count ?? 0, entries.length) - shown.length);
</script>

{#if entries.length === 0 && !note}
	<EmptyState title={emptyTitle} text={emptyText} />
{:else}
	<div class="status-list">
		{#if shown.length}
			<ul role="list">
				{#each shown as r (r.key)}
					<li>
						<span class="title">{#if r.ltr}<Ltr text={r.title} />{:else}{r.title}{/if}</span>
						{#if r.state}<span class="state"><Badge tone={r.tone ?? 'neutral'}>{r.state}</Badge></span>{/if}
						{#if r.sub}<span class="sub">{#if r.subLtr}<Ltr text={r.sub} />{:else}{r.sub}{/if}</span>{/if}
						{#if r.when}<span class="when">{r.when}</span>{/if}
					</li>
				{/each}
			</ul>
		{/if}
		{#if rest > 0}<p class="more">{HOME.more(rest)}</p>{/if}
		{#if note}<p class="note">{note}</p>{/if}
	</div>
{/if}

<style>
	.status-list {
		display: flex;
		flex-direction: column;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
		min-inline-size: 0;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	/* Two lines a row: the name and its state, then the second line and the time. */
	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		column-gap: var(--space-gap-stack);
		row-gap: 0.15rem;
		padding: 0.6rem var(--space-inset-card);
	}
	li + li,
	.more,
	ul + .note {
		border-block-start: 1px solid var(--color-border-default);
	}
	.title {
		grid-column: 1;
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.state {
		grid-column: 2;
		justify-self: end;
	}
	.sub,
	.when {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.sub {
		grid-column: 1;
		overflow-wrap: anywhere;
	}
	.when {
		grid-column: 2;
		justify-self: end;
		white-space: nowrap;
	}
	.more,
	.note {
		margin: 0;
		padding: 0.6rem var(--space-inset-card);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
