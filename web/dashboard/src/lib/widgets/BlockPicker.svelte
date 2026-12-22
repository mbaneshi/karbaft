<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import LessonHint from './LessonHint.svelte';
	import { UI } from '$lib/messages/ui';
	import type { BlockDef } from '$lib/types';

	/**
	 * "+ add a block here": opens the block catalogue (FD-27) as a visual
	 * picker, by purpose group, each block with its icon and one Persian line.
	 */
	let {
		groups,
		where,
		label = UI.addBlockHere,
		onpick
	}: {
		groups: { label: string; defs: BlockDef[] }[];
		/** Names the place, for screen readers: «بخش ۲». */
		where: string;
		/** The button's text: «افزودن بلوک در این بخش» unless a container says otherwise. */
		label?: string;
		onpick: (type: string) => void;
	} = $props();

	let open = $state(false);
	function pick(type: string) {
		open = false;
		onpick(type);
	}
</script>

<div class="add">
	<Button icon="plus" aria-label="{label} ({where})" onclick={() => (open = true)}>{label}</Button>
</div>

<Dialog bind:open title={UI.addBlock} description={UI.pickBlockHint}>
	{#each groups as g (g.label)}
		<section class="group" aria-label={g.label || undefined}>
			{#if g.label}<h3>{g.label}</h3>{/if}
			<ul>
				{#each g.defs as d (d.type)}
					<li>
						<button type="button" class="card" onclick={() => pick(d.type)}>
							<span class="ic"><Icon name={d.icon ?? 'squares'} size={24} /></span>
							<span class="text">
								<span class="name">{d.label}</span>
								{#if d.hint}<span class="hint">{d.hint}</span>{/if}
							</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/each}
	<p class="missing"><LessonHint id="moduleBlocks" /> {UI.missingBlock}</p>
</Dialog>

<style>
	.missing {
		display: flex;
		align-items: center;
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.add {
		display: flex;
		justify-content: center;
		padding-block: 0.25rem;
		border: 1px dashed var(--color-border-strong);
		border-radius: var(--radius-card);
	}
	.group + .group {
		margin-block-start: var(--space-gap-stack);
	}
	h3 {
		margin: 0 0 0.5rem;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.5rem;
	}
	.card {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		inline-size: 100%;
		min-block-size: var(--size-touch);
		padding: 0.6rem 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		font: inherit;
		text-align: start;
		cursor: pointer;
		transition: background var(--motion-fast), border-color var(--motion-fast);
	}
	.card:hover {
		background: var(--color-surface-hover);
		border-color: var(--color-border-strong);
	}
	.card:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.ic {
		display: grid;
		place-items: center;
		flex: none;
		inline-size: 2.5rem;
		block-size: 2.5rem;
		border-radius: var(--radius-control);
		background: var(--color-surface-sunken);
		color: var(--color-text-brand);
	}
	.text {
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}
	.name {
		font-weight: 600;
	}
	.hint {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
