<script lang="ts">
	import { base } from '$app/paths';
	import { COMMA } from '$lib/i18n';
	import { Badge, Link } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { apptInfo, loadUpcoming, type UpcomingBooking } from './appointments/data';
	import { APPT } from './appointments/messages';

	/**
	 * The next five bookings on the dashboard home, soonest first, and how
	 * many wait for a confirmation. Shows nothing when booking is off or the
	 * person may not read it.
	 */
	let rows = $state<UpcomingBooking[] | null>(null);
	let waiting = $state(0);

	$effect(() => {
		(async () => {
			try {
				if (!(await apptInfo())) return;
				const out = await loadUpcoming({ live: true, limit: 5 });
				rows = out.bookings;
				waiting = out.waiting;
			} catch {
				rows = null;
			}
		})();
	});
</script>

{#if rows}
	<section aria-labelledby="ov-bookings" class="bookings" data-testid="next-bookings">
		<h2 id="ov-bookings">{APPT.next}</h2>
		{#if waiting}<p><Badge tone="warning">{APPT.waiting(faDigits(waiting))}</Badge></p>{/if}
		{#if rows.length}
			<ul>
				{#each rows as b (b.id)}
					<li>
						<a href="{base}/appointments?day={b.date}">
							<strong>{b.day_label}{COMMA}<bdi>{b.start_label}</bdi></strong>
							<span>{b.name}</span>
							<span class="sub">{b.service}</span>
						</a>
					</li>
				{/each}
			</ul>
			<p><Link href="{base}/appointments/all">{APPT.allBookings}</Link></p>
		{:else}
			<p class="sub">{APPT.noneAhead}</p>
		{/if}
	</section>
{/if}

<style>
	.bookings {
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
		gap: var(--space-gap-inline);
	}
	a {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1rem;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		color: inherit;
		text-decoration: none;
	}
	.sub {
		color: var(--color-text-muted);
	}
</style>
