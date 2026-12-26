<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { base } from '$app/paths';
	import { Badge, Button, Link } from '$lib/components';
	import { updateEntity } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { jalali, jalaliDay } from '$lib/jalali';
	import type { EntityRow } from '$lib/types';
	import { crmInfo, listAll, siteTz } from './data';
	import { dayIn, dueFollowUps, isOverdue, openDraftOpportunities } from './logic';
	import { CRM } from './messages';

	/**
	 * The one list of today on the dashboard home: open tasks due today or
	 * before (the `work` module), and open opportunities whose next follow-up
	 * is due. With no tasks module it reads «پیگیری‌های امروز», as before.
	 * Shows nothing at all when neither has anything it may read.
	 */
	let due = $state<EntityRow[] | null>(null);
	let titles = $state<Record<string, string>>({});
	let tz = $state('Asia/Tehran');
	/** Opportunities that already have a draft waiting in the queue. */
	let drafted = $state<Set<string>>(new Set());
	const now = new Date();

	/** Open tasks due by today; null when the module is off or unreadable. */
	let tasks = $state<EntityRow[] | null>(null);
	let failed = $state(false);
	$effect(() => {
		(async () => {
			try {
				if (!(await modules()).some((m) => m.id === 'work' && m.enabled)) return;
				const res = await listAll('work_task');
				const today = dayIn(now, tz);
				tasks = res.items
					.filter((t) => t.data.state === 'open' && String(t.data.due) <= today)
					.sort((a, b) => String(a.data.due).localeCompare(String(b.data.due)));
			} catch {
				tasks = null;
			}
		})();
	});

	/** Where the thing a task is about is; the task itself when it is about nothing. */
	function about(t: EntityRow): string {
		const id = encodeURIComponent(String(t.data.about_id ?? ''));
		if (t.data.about === 'request' && id) return `${base}/e/lead/${id}`;
		if (t.data.about === 'bookings' && id) return `${base}/appointments?date=${id}`;
		return `${base}/e/work_task/${encodeURIComponent(t.id)}`;
	}

	async function done(t: EntityRow) {
		failed = false;
		try {
			await updateEntity('work_task', t.id, { ...t.data, state: 'done' }, t.version);
			tasks = (tasks ?? []).filter((x) => x.id !== t.id);
		} catch {
			failed = true;
		}
	}

	$effect(() => {
		(async () => {
			try {
				const info = await crmInfo();
				if (!info) return;
				tz = siteTz(info.crm_opportunity);
				const res = await listAll('crm_opportunity');
				if (!res.items.length) return;
				titles = res.refTitles;
				if (info.crm_outreach_draft) {
					try {
						const d = await listAll('crm_outreach_draft');
						drafted = openDraftOpportunities(d.items);
					} catch {
						drafted = new Set();
					}
				}
				due = dueFollowUps(res.items, now, tz);
			} catch {
				due = null;
			}
		})();
	});
</script>

{#if due || tasks}
	<section aria-labelledby="ov-followups" class="followups" data-testid="followups">
		<h2 id="ov-followups">{tasks ? CRM.todayTitle : CRM.followUpsTitle}</h2>
		{#if failed}<p class="none" role="alert">{CRM.taskFailed}</p>{/if}
		{#if !due?.length && !tasks?.length}
			<p class="none">{tasks ? CRM.todayNone : CRM.followUpsNone}</p>
		{:else}
			<ul>
				{#each tasks ?? [] as t (t.id)}
					{@const late = String(t.data.due) < dayIn(now, tz)}
					<li>
						<a href={about(t)}>{String(t.data.title ?? '')}</a>
						{#if t.data.assignee}<span class="sub">{String(t.data.assignee)}</span>{/if}
						<span class="sub">{jalaliDay(String(t.data.due))}</span>
						<Badge tone={late ? 'warning' : 'info'}>{late ? CRM.overdue : CRM.today}</Badge>
						<Write><Button variant="quiet" aria-label="{CRM.taskDone}: {String(t.data.title)}" onclick={() => done(t)}>{CRM.taskDone}</Button></Write>
					</li>
				{/each}
				{#each due ?? [] as o (o.id)}
					{@const at = String(o.data.next_follow_up)}
					<li>
						<a href="{base}/e/crm_opportunity/{encodeURIComponent(o.id)}">{String(o.data.title ?? '')}</a>
						{#if typeof o.data.business === 'string' && titles[o.data.business]}
							<span class="sub">{titles[o.data.business]}</span>
						{/if}
						<span class="sub">{jalali(at)}</span>
						{#if o.data.stale === true}<Badge tone="warning">{CRM.staleBadge}</Badge>{/if}
						{#if drafted.has(o.id)}<a class="sub" href="{base}/crm/queue">{CRM.hasOpenDraft}</a>{/if}
						<Badge tone={isOverdue(at, now, tz) ? 'warning' : 'info'}>{isOverdue(at, now, tz) ? CRM.overdue : CRM.today}</Badge>
					</li>
				{/each}
			</ul>
		{/if}
		<p class="more">
			{#if tasks}<Link href="{base}/e/work_task">{CRM.allTasks}</Link>{/if}
			{#if due}<Link href="{base}/crm">{CRM.followUpsAll}</Link>{/if}
		</p>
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
		display: flex;
		gap: var(--space-gap-stack);
		margin: 0.5rem 0 0;
		font-size: var(--font-size-sm);
	}
</style>
