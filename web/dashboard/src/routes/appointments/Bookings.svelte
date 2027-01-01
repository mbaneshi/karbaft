<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, EmptyState, ErrorPanel, Link, PageHeader, Skeleton } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityInfo } from '$lib/types';
	import { apptInfo, loadUpcoming, statusLabel, type UpcomingBooking } from './data';
	import { APPT } from './messages';

	/** Every booking by its own time: the ones ahead soonest first, or the past ones newest first. */
	let { shows }: { shows: 'ahead' | 'past' } = $props();
	// The address says which it opens on; the two buttons change it in place.
	// svelte-ignore state_referenced_locally
	let past = $state(shows === 'past');
	let info = $state<Record<string, EntityInfo> | null>(null);
	let rows = $state<UpcomingBooking[] | null>(null);
	let failure = $state('');
	let attempt = $state(0);

	$effect(() => {
		const p = past;
		void attempt;
		rows = null;
		failure = '';
		(async () => {
			try {
				const [i, out] = await Promise.all([apptInfo(), loadUpcoming({ past: p, limit: 200 })]);
				if (p !== past) return;
				info = i;
				rows = out.bookings;
			} catch (e) {
				failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			}
		})();
	});
</script>

<PageHeader title={APPT.allBookings} description={APPT.allIntro}>
	{#snippet actions()}
		<Button icon="calendar" onclick={() => goto(`${base}/appointments`)}>{APPT.title}</Button>
	{/snippet}
</PageHeader>

<div class="tabs">
	<Button variant={past ? 'secondary' : 'primary'} aria-pressed={!past} onclick={() => (past = false)}>{APPT.ahead}</Button>
	<Button variant={past ? 'primary' : 'secondary'} aria-pressed={past} onclick={() => (past = true)}>{APPT.past}</Button>
</div>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !rows}
	<Skeleton lines={6} />
{:else if !rows.length}
	<EmptyState title={past ? APPT.nonePast : APPT.noneAhead} icon="calendar" />
{:else}
	<table aria-label={APPT.allBookings}>
		<thead>
			<tr>
				{#each Object.values(APPT.col) as c (c)}<th scope="col">{c}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each rows as b (b.id)}
				<tr>
					<td data-label={APPT.col.day}>{b.day_label}</td>
					<td data-label={APPT.col.time}><bdi>{b.start_label}</bdi></td>
					<td data-label={APPT.col.name}><Link href="{base}/e/booking/{b.id}">{b.name}</Link></td>
					<td data-label={APPT.col.service}>{b.service}</td>
					<td data-label={APPT.col.provider}>{b.provider}</td>
					<td data-label={APPT.col.status}>{statusLabel(info, b.status)}</td>
					<td data-label={APPT.col.code}><bdi dir="ltr">{b.tracking_code}</bdi></td>
					<td data-label={APPT.col.updated}>{jalali(b.updated_at)}</td>
				</tr>
			{/each}
		</tbody>
	</table>
{/if}

<p><Link href="{base}/e/booking">{APPT.search}</Link></p>

<style>
	.tabs {
		display: flex;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
	}
	th,
	td {
		text-align: start;
		padding: 0.5rem;
		border-block-end: 1px solid var(--color-border-default);
	}
	@media (max-width: 60rem) {
		thead {
			position: absolute;
			clip-path: inset(50%);
			inline-size: 1px;
			block-size: 1px;
			overflow: hidden;
		}
		table,
		tbody,
		tr,
		td {
			display: block;
		}
		tr {
			padding: var(--space-inset-card);
			margin-block-end: var(--space-gap-stack);
			border: 1px solid var(--color-border-default);
			border-radius: var(--radius-card);
			background: var(--color-surface-raised);
		}
		td {
			display: flex;
			justify-content: space-between;
			gap: var(--space-gap-inline);
			padding: 0.2rem 0;
			border: 0;
		}
		td::before {
			content: attr(data-label);
			color: var(--color-text-muted);
		}
	}
</style>
