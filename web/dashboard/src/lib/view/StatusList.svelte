<script lang="ts">
	import { getContext } from 'svelte';
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import { HOME } from '$lib/messages/home';
	import type { StatusRow } from './operatorItems';
	import { ROW_ACTIONS, type RowActions } from './rowActions';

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

	const actions = getContext<RowActions | undefined>(ROW_ACTIONS);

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
					{@const action = actions?.(r.key)}
					<li>
						<div class="line">
							<span class="title">{#if r.href}<a href={r.href}>{r.title}</a>{:else if r.ltr}<Ltr text={r.title} />{:else}{r.title}{/if}</span>
							{#if r.state}<Badge tone={r.tone ?? 'neutral'}>{r.state}</Badge>{/if}
						</div>
						{#if r.sub || r.when}
							<div class="line second">
								<span class="sub">{#if r.sub}{#if r.subLtr}<Ltr text={r.sub} />{:else}{r.sub}{/if}{/if}</span>
								{#if r.when}<span class="when">{r.when}</span>{/if}
							</div>
						{/if}
						{#if action}
							<div class="act"><Button variant="primary" aria-label={action.name} onclick={action.run}>{action.label}</Button></div>
						{/if}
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
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
		padding: 0.6rem var(--space-inset-card);
	}
	li + li,
	.more,
	ul + .note {
		border-block-start: 1px solid var(--color-border-default);
	}
	.act {
		display: flex;
		justify-content: flex-end;
		padding-block-start: var(--space-gap-inline);
	}
	.line {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		column-gap: var(--space-gap-stack);
	}
	.title {
		font-weight: 600;
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	.title a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	.second {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.sub {
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	.when {
		flex: none;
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
