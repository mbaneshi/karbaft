<script lang="ts">
	import { jalali } from './jalali';
	import { Button, Ltr } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { ENTITIES } from '$lib/messages/entities';
	import type { Revision } from './types';

	/** An entity's saved versions, newest first; restore puts one into the form, unsaved. */
	let {
		revisions,
		onrestore,
		idPrefix = 'rev-'
	}: { revisions: Revision[]; onrestore: (data: Record<string, unknown>) => void; idPrefix?: string } = $props();

	/**
	 * Who saved a version: the person's username, or a Persian label for the
	 * system, the assistant and visitors; never the raw `sub`. Servers before
	 * `actor_kind` only send `actor`, read the same way.
	 */
	function who(r: Revision): { name?: string; label?: string } {
		const kind = r.actor_kind ?? (r.actor === 'system' ? 'system' : r.actor.startsWith('agent:') ? 'agent' : r.actor === 'visitor' ? 'visitor' : 'human');
		const name = r.actor_name ?? (r.actor_kind ? undefined : kind === 'human' ? r.actor : undefined);
		if (kind === 'human') return name ? { name } : { label: ENTITIES.actors.unknown };
		if (kind === 'agent') return name ? { label: ENTITIES.agentFor, name } : { label: ENTITIES.actors.agent };
		if (kind === 'system') return { label: ENTITIES.actors.system };
		if (kind === 'visitor') return { label: ENTITIES.actors.visitor };
		return { label: ENTITIES.actors.unknown };
	}
</script>

<section class="revisions" aria-labelledby="{idPrefix}title">
	<h2 id="{idPrefix}title">{ENTITIES.history}</h2>
	<p class="intro">{ENTITIES.historyIntro}</p>
	{#if revisions.length === 0}
		<p class="muted">{ENTITIES.historyEmpty}</p>
	{:else}
		<ol>
			{#each revisions as r, i (r.version + r.event + r.at)}
				{@const by = who(r)}
				<li>
					<div class="what" id="{idPrefix}{i}">
						<span class="version">{ENTITIES.version(faDigits(String(r.version)))}</span>
						<span>{ENTITIES.events[r.event] ?? r.event}</span>
						<span class="muted"
							><time datetime={r.at}>{jalali(r.at)}</time> ·
							{#if by.label}{by.label}{/if}{#if by.label && by.name}{' '}{/if}{#if by.name}<Ltr text={by.name} />{/if}</span
						>
					</div>
					{#if r.data && r.event !== 'deleted'}
						<Button variant="quiet" aria-describedby="{idPrefix}{i}" onclick={() => onrestore(r.data)}>{ENTITIES.restore}</Button>
					{/if}
				</li>
			{/each}
		</ol>
	{/if}
</section>

<style>
	.revisions {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.intro {
		margin: 0.25rem 0 var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	li:first-child {
		border-block-start: 0;
	}
	.what {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem var(--space-gap-inline);
		align-items: baseline;
	}
	.version {
		font-weight: 700;
	}
	.muted {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
