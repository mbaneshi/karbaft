<script lang="ts">
	import { base } from '$app/paths';
	import { listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { Badge, Link, Ltr } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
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
	let waiting = $state<EntityRow[]>([]);
	/** More rows exist than were read, so the count is a floor. */
	let more = $state(false);

	$effect(() => {
		(async () => {
			try {
				const on = (await modules()).some((m) => m.id === 'leads' && m.enabled);
				if (!on) return;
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
					<Ltr text={String(r.data.phone ?? '')} />
					{#if r.updated_at}<span class="sub">{jalali(r.updated_at)}</span>{/if}
				</li>
			{/each}
		</ul>
		<p><Link href="{base}/e/lead">{T.all}</Link></p>
	</section>
{/if}

<style>
	.requests {
		margin-block-end: var(--space-gap-stack);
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
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-strong);
	}
	li a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	.sub {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	p {
		margin-block: var(--space-gap-inline) 0;
	}
</style>
