<script lang="ts">
	import { base } from '$app/paths';
	import { Badge, Link } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import type { EntityRow } from '$lib/types';
	import { crmInfo, listAll, siteTz } from './data';
	import { dueFollowUps, isOverdue } from './logic';
	import { CRM } from './messages';

	/**
	 * «پیگیری‌های امروز» on the dashboard home: open opportunities whose next
	 * follow-up is today or overdue, each linked to its record. Shows nothing
	 * at all when the CRM is off, holds no opportunity yet, or the person
	 * cannot read opportunities.
	 */
	let due = $state<EntityRow[] | null>(null);
	let titles = $state<Record<string, string>>({});
	let tz = $state('Asia/Tehran');
	const now = new Date();

	$effect(() => {
		(async () => {
			try {
				const info = await crmInfo();
				if (!info) return;
				tz = siteTz(info.crm_opportunity);
				const res = await listAll('crm_opportunity');
				if (!res.items.length) return;
				titles = res.refTitles;
				due = dueFollowUps(res.items, now, tz);
			} catch {
				due = null;
			}
		})();
	});
</script>

{#if due}
	<section aria-labelledby="ov-followups" class="followups" data-testid="followups">
		<h2 id="ov-followups">{CRM.followUpsTitle}</h2>
		{#if due.length === 0}
			<p class="none">{CRM.followUpsNone}</p>
		{:else}
			<ul>
				{#each due as o (o.id)}
					{@const at = String(o.data.next_follow_up)}
					<li>
						<a href="{base}/e/crm_opportunity/{encodeURIComponent(o.id)}">{String(o.data.title ?? '')}</a>
						{#if typeof o.data.business === 'string' && titles[o.data.business]}
							<span class="sub">{titles[o.data.business]}</span>
						{/if}
						<span class="sub">{jalali(at)}</span>
						<Badge tone={isOverdue(at, now, tz) ? 'warning' : 'info'}>{isOverdue(at, now, tz) ? CRM.overdue : CRM.today}</Badge>
					</li>
				{/each}
			</ul>
		{/if}
		<p class="more"><Link href="{base}/crm">{CRM.followUpsAll}</Link></p>
	</section>
{/if}

<style>
	.followups {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 0.4rem;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.6rem;
		padding: 0.6rem var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	li a {
		font-weight: 600;
		color: inherit;
	}
	.sub,
	.none {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.none {
		margin: 0;
	}
	.more {
		margin: 0.5rem 0 0;
		font-size: var(--font-size-sm);
	}
</style>
