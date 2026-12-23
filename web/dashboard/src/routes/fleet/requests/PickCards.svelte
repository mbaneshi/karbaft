<script lang="ts" module>
	import type { Preview } from './previews';

	export type Option = { value: string; label: string; about?: string; preview?: Preview };
</script>

<script lang="ts">
	import { untrack } from 'svelte';
	import { Icon, Ltr } from '$lib/components';
	import { REQUESTS } from '$lib/messages/fleet';

	/**
	 * One choice among cards: a native radio group, so the arrow keys and a
	 * screen reader work as with any radios. A card is the first screen's
	 * picture when there is one, the name, a line about it and the two
	 * colours; the chosen one has an outline and a check.
	 */
	let {
		id,
		legend,
		hint,
		options,
		value = $bindable(),
		error,
		required = false,
		first = Infinity
	}: {
		id: string;
		legend: string;
		hint?: string;
		options: Option[];
		value: string;
		error?: string;
		required?: boolean;
		/** How many cards show at once; the rest wait behind «همه را ببینید». */
		first?: number;
	} = $props();

	// The card chosen when the form opens leads, so it is never behind the
	// fold; choosing another later moves nothing.
	const lead = untrack(() => value);
	const ordered = $derived([...options].sort((a, b) => Number(b.value === lead) - Number(a.value === lead)));
	const shown = $derived(ordered.slice(0, first));
	const rest = $derived(ordered.slice(first));
	// A card chosen from outside (the form changing its mind) is never left
	// behind the fold.
	let open = $state(false);
	$effect(() => {
		if (rest.some((o) => o.value === value)) open = true;
	});

	const described = $derived([hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined);
</script>

{#snippet card(o: Option)}
			{@const at = `${id}-${o.value || 'default'}`}
			<div class="card" class:chosen={o.value === value}>
				<label>
					<input
						type="radio"
						name={id}
						value={o.value}
						bind:group={value}
						{required}
						aria-labelledby="{at}-name"
						aria-describedby={o.about ? `${at}-about` : undefined}
					/>
					{#if o.preview}
						<img src={o.preview.thumb} alt="" width="180" height="320" />
					{/if}
					<span class="name" id="{at}-name">
						{#if o.value === value}<Icon name="check" />{/if}
						{o.label}
					</span>
					{#if o.about}<span class="about" id="{at}-about">{o.about}</span>{/if}
					{#if o.preview}
						<span class="colors">
							{#each o.preview.colors as c, i (i)}
								<span class="color"><span class="swatch" style:background={c} aria-hidden="true"></span><Ltr text={c} /></span>
							{/each}
						</span>
					{/if}
				</label>
				{#if o.preview && o.value === value}
					<a href={o.preview.large} target="_blank" rel="noopener">{REQUESTS.enlarge}</a>
				{/if}
			</div>
{/snippet}

<fieldset aria-describedby={described}>
	<legend>{legend}</legend>
	{#if hint}<p class="hint" id="{id}-hint">{hint}</p>{/if}
	<div class="cards">
		{#each shown as o (o.value)}
			{@render card(o)}
		{/each}
	</div>
	{#if rest.length > 0}
		<details bind:open>
			<summary>{REQUESTS.seeAll}</summary>
			<div class="cards">
				{#each rest as o (o.value)}
					{@render card(o)}
				{/each}
			</div>
		</details>
	{/if}
	{#if error}<p class="error" role="alert" id="{id}-error">{error}</p>{/if}
</fieldset>

<style>
	fieldset {
		border: 0;
		margin: 0;
		padding: 0;
		min-inline-size: 0;
	}
	legend {
		font-weight: 600;
		padding: 0;
	}
	.hint,
	.error {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.error {
		margin: var(--space-gap-inline) 0 0;
		color: var(--color-state-danger);
	}
	.cards {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(7.5rem, 1fr));
		gap: var(--space-gap-stack);
		align-items: start;
	}
	.card {
		display: flex;
		flex-direction: column;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		padding: var(--space-gap-inline);
		min-inline-size: 0;
	}
	.chosen {
		border-color: var(--color-accent-default);
		outline: 2px solid var(--color-accent-default);
	}
	.card:has(input:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	label {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-block-size: var(--size-touch);
		cursor: pointer;
	}
	/* The whole card is the radio: it keeps its place for the keyboard and the pointer. */
	input {
		position: absolute;
		inset: 0;
		inline-size: 100%;
		block-size: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	img {
		inline-size: 100%;
		max-inline-size: 180px;
		block-size: auto;
		margin-inline: auto;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
	}
	.name {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.about,
	.colors,
	a {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.colors {
		display: flex;
		flex-wrap: wrap;
		column-gap: var(--space-gap-inline);
	}
	.color {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
	}
	.swatch {
		inline-size: 0.875rem;
		block-size: 0.875rem;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-control);
	}
	summary {
		padding-block: 0.75rem;
		cursor: pointer;
		font-weight: 600;
	}
	summary:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
		color: inherit;
	}
</style>
