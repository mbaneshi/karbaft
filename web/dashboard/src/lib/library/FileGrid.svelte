<script lang="ts" module>
	/** One file as the grid shows it. The grid knows nothing of where it came from. */
	export interface Card {
		id: string;
		name: string;
		type: string;
		icon: string;
		preview?: string;
		/** Lines under the name. */
		meta: string[];
		marks: { text: string; tone?: 'neutral' | 'info' | 'warning'; hint?: string }[];
		note?: string;
		/** May be ticked for a change to many. */
		pickable?: boolean;
	}
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Badge, Icon } from '$lib/components';
	import { ASSETS } from '$lib/messages/assets';
	import { FILES } from '$lib/messages/files';

	let {
		cards,
		selected = $bindable([]),
		onopen,
		onbroken,
		actions
	}: {
		cards: Card[];
		selected?: string[];
		onopen: (id: string) => void;
		onbroken?: (id: string) => void;
		/** The corner of a tile. */
		actions?: Snippet<[Card]>;
	} = $props();
</script>

<ul class="files">
	{#each cards as c (c.id)}
		<li class="tile" aria-labelledby="file-{c.id}" data-file={c.id}>
			<button type="button" class="thumb" aria-label={FILES.previewOf(c.name)} onclick={() => onopen(c.id)}>
				{#if c.preview}
					<img src={c.preview} alt="" loading="lazy" decoding="async" onerror={() => onbroken?.(c.id)} />
				{:else}
					<span class="type-icon"><Icon name={c.icon} size={36} /></span>
				{/if}
			</button>
			{#if c.pickable}
				<input class="pick-box" type="checkbox" aria-label={ASSETS.select(c.name)} value={c.id} bind:group={selected} />
			{/if}
			<div class="info">
				<span class="name" id="file-{c.id}" title={c.name} dir="auto">{c.name}</span>
				<span class="meta">{c.type}</span>
				{#each c.meta as line (line)}<span class="meta">{line}</span>{/each}
				{#if c.marks.length || c.note}
					<span class="tags">
						{#each c.marks as m (m.text)}<span title={m.hint}><Badge tone={m.tone}>{m.text}</Badge></span>{/each}
						{#if c.note}<span class="expiry">{c.note}</span>{/if}
					</span>
				{/if}
			</div>
			{@render actions?.(c)}
		</li>
	{/each}
</ul>

<style>
	.pick-box {
		position: absolute;
		inset-block-start: 0.5rem;
		inset-inline-start: 0.5rem;
		inline-size: 1.5rem;
		block-size: 1.5rem;
	}
	.files {
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 12rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.tile {
		position: relative;
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		transition: border-color var(--motion-fast);
	}
	.tile:hover {
		border-color: var(--color-border-strong);
	}
	.thumb {
		display: grid;
		place-items: center;
		aspect-ratio: 4 / 3;
		inline-size: 100%;
		padding: 0;
		border: 0;
		border-start-start-radius: var(--radius-card);
		border-start-end-radius: var(--radius-card);
		border-block-end: 1px solid var(--color-border-default);
		background: var(--color-surface-sunken);
		overflow: hidden;
		cursor: zoom-in;
	}
	.thumb:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.thumb img {
		inline-size: 100%;
		block-size: 100%;
		object-fit: cover;
	}
	.type-icon {
		color: var(--color-text-muted);
	}
	.info {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		padding: 0.5rem 0.75rem 0.625rem;
		min-inline-size: 0;
		font-size: var(--font-size-sm);
	}
	.name {
		font-weight: 600;
		/* The dashboard is RTL; a Latin name keeps its own direction (truncated at its end) but sits on the right. */
		text-align: right;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.meta,
	.expiry {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.tags {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem;
		margin-block-start: 0.25rem;
	}
	/* Two thumbnails per row on a phone; the details then wrap instead of being cut. */
	@media (max-width: 40rem) {
		.files {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: var(--space-gap-inline);
		}
		.meta {
			white-space: normal;
		}
	}
</style>
