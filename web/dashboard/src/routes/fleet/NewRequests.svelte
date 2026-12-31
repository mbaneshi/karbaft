<script lang="ts">
	import { base } from '$app/paths';
	import { listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { Badge, Link, Ltr } from '$lib/components';
	import { faDigits, latinDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { REQUESTS as FLEET_REQUESTS } from '$lib/messages/fleet';
	import { mayRequestSite } from './mayRequestSite';
	import { REQUESTS as T } from '$lib/messages/requests';
	import type { EntityRow } from '$lib/types';

	/**
	 * Visitors' requests nobody has handled yet, on the dashboard home, newest
	 * first, with their count. Read from the site's own rows, so a request
	 * shows here whether or not any alert reached the owner. Shows nothing
	 * when there is none, the leads module is off, or the person may not read
	 * requests.
	 */
	const SHOWN = 5;
	/** The operator home offers to make a site request from each message. */
	let { demo = false }: { demo?: boolean } = $props();
	let canDemo = $state(false);
	$effect(() => {
		if (demo) mayRequestSite().then((yes) => (canDemo = yes));
	});
	let waiting = $state<EntityRow[]>([]);
	/** More rows exist than were read, so the count is a floor. */
	let more = $state(false);
	/** The number as a phone dials it: Latin digits and a leading `+`. */
	const dial = (phone: string) => latinDigits(phone).replace(/[^0-9+]/g, '');

	$effect(() => {
		(async () => {
			try {
				const on = (await modules()).some((m) => m.id === 'leads' && m.enabled);
				if (!on) return;
				// Limit: only the 200 most recently changed rows are read, so an
				// older new request can be missing from the list and the count
				// (the `+` says more rows exist). Sorting by arrival waits for
				// `created_at` on list rows.
				const page = await listEntities('lead', { sort: 'updated_at', desc: true, limit: 200 });
				waiting = page.items.filter((r) => r.data.status === 'new');
				more = Boolean(page.next);
			} catch {
				waiting = [];
			}
		})();
	});
</script>

{#if waiting.length}
	<section aria-labelledby="ov-requests" class="requests" data-testid="new-requests">
		<h2 id="ov-requests">
			{T.title}
			<Badge tone="warning">{faDigits(waiting.length)}{more ? '+' : ''}</Badge>
		</h2>
		<ul>
			{#each waiting.slice(0, SHOWN) as r (r.id)}
				<li>
					<a href="{base}/e/lead/{encodeURIComponent(r.id)}">{String(r.data.name ?? '')}</a>
					{#if r.updated_at}<span class="sub">{jalali(r.updated_at)}</span>{/if}
					{#if r.data.phone}
						<span class="call"><a href="tel:{dial(String(r.data.phone))}"><Ltr text={String(r.data.phone)} /></a></span>
					{/if}
					{#if canDemo}
						<a class="demo" href="{base}/fleet/requests?lead={encodeURIComponent(r.id)}" aria-label={FLEET_REQUESTS.makeDemoFor(String(r.data.name ?? ''))}>{FLEET_REQUESTS.makeDemo}</a>
					{/if}
				</li>
			{/each}
		</ul>
		<p><Link href="{base}/e/lead">{T.all}</Link></p>
	</section>
{/if}

<style>
	.requests {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		display: flex;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block: 0 var(--space-gap-inline);
		font-size: var(--font-size-lg);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		overflow: hidden;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 var(--space-gap-stack);
		padding: 0.25rem var(--space-inset-card);
	}
	li + li {
		border-block-start: 1px solid var(--color-border-default);
	}
	li:hover {
		background: var(--color-surface-hover);
	}
	li a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	/* A button of its own at the row's end, so a tap on the number never opens the request. */
	.call {
		margin-inline-start: auto;
	}
	.demo {
		font-weight: 600;
	}
	.sub {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	p {
		margin-block: var(--space-gap-inline) 0;
	}
	p :global(.link) {
		text-decoration: none;
	}
</style>
