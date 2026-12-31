<script lang="ts">
	import { untrack } from 'svelte';
	import Write from '$lib/Write.svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { may } from '$lib/session.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, Button, EmptyState, ErrorPanel, PageHeader, Skeleton, toasts } from '$lib/components';
	import { fromIso, toIso, today } from '$lib/components/jalaliCalendar';
	import { problemMessage } from '$lib/messages';
	import type { EntityInfo } from '$lib/types';
	import JalaliDate from '$lib/widgets/JalaliDate.svelte';
	import NewBooking from '../../routes/appointments/NewBooking.svelte';
	import { apptInfo, type DayOut, loadDay, loadUpcoming, type ReminderLine, setStatus, type UpcomingBooking } from '../../routes/appointments/data';
	import { faDigits } from '$lib/components/digits';
	import { APPT } from '../../routes/appointments/messages';
	import { DELIVERY_WHY } from '$lib/messages/delivery';

	/**
	 * One day's schedule, a column per provider (stacked on phones). Each
	 * booking offers exactly the moves the server allows from its status;
	 * every move is the `appointment.set_status` command, so it is audited.
	 */
	let { read = apptInfo, dayOf = loadDay, ahead = loadUpcoming, send = setStatus, mayOpen = () => true }: { read?: typeof apptInfo; dayOf?: typeof loadDay; ahead?: typeof loadUpcoming; send?: typeof setStatus; mayOpen?: () => boolean } = $props();
	let info = $state<Record<string, EntityInfo> | null>(null);
	let off = $state(false);
	let failure = $state('');
	let day = $state<(DayOut & { asked: string }) | null>(null);
	/** A link names its day: `?day=` from the home screen, `?date=` from a task. */
	const query = new URLSearchParams(typeof location === 'undefined' ? '' : location.search);
	const asked = query.get('day') ?? query.get('date');
	let date = $state<string | null>(asked && fromIso(asked) ? asked : toIso(today()));
	/** What is booked in the seven days after today, said while today is shown. */
	let week = $state<UpcomingBooking[]>([]);
	$effect(() => {
		void attempt;
		const from = toIso(today());
		const until = toIso(today().add({ days: 7 }));
		ahead({ live: true, limit: 200 }).then(
			(o) => (week = o.bookings.filter((b) => b.date > (from ?? '') && b.date <= (until ?? ''))),
			() => (week = [])
		);
	});
	/** The answer for the chosen day. Until it is there, nothing of another day stands under this date. */
	const shown = $derived(day?.asked === date ? day : null);
	let attempt = $state(0);
	let busy = $state<string | null>(null);
	let creating = $state(false);
	/** The day view's words in the site's own term (`provider_label`), which is no day's: the last answer's stays. */
	const words = $derived(APPT.words(day?.provider_label));
	/** The booking being moved, with what the picker starts from. */
	let moving = $state<{ id: string; service: string; provider: string } | null>(null);
	let movingOpen = $state(false);
	$effect(() => {
		if (!movingOpen) moving = null;
	});

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	const statusField = $derived(info?.booking?.schema.properties?.status as { enum?: string[]; 'x-labels'?: string[] } | undefined);
	const label = (s: string) => statusField?.['x-labels']?.[statusField.enum?.indexOf(s) ?? -1] ?? s;
	const tone = (s: string) =>
		s === 'attended' || s === 'confirmed' ? 'success' : s === 'no_show' || s === 'cancelled' ? 'danger' : s.startsWith('pending') ? 'warning' : 'info';

	/** What became of the reminder, in one line; empty when there is nothing to say. */
	function reminder(r: ReminderLine | null | undefined): string {
		if (!r) return '';
		if (!r.message) return APPT.noReminder[r.reason ?? ''] ? APPT.reminderOf(APPT.noReminder[r.reason ?? '']) : '';
		const { stage, why } = r.message;
		const said = `${APPT.reminder[stage] ?? stage}${why && DELIVERY_WHY[why] ? ` (${DELIVERY_WHY[why]})` : ''}`;
		return r.reason === 'approval' ? APPT.approvalOf(said) : APPT.reminderOf(said);
	}
	const missed = (r: ReminderLine | null | undefined) => !!r && (!r.message || ['failed', 'undelivered'].includes(r.message.stage));

	/** Only the latest question may write: a slow answer for one day must not stand under another. */
	let latest = 0;
	async function load(asked: string | null) {
		const mine = ++latest;
		failure = '';
		try {
			if (!info) {
				const found = await read();
				if (mine !== latest) return;
				info = found;
				if (!info) {
					off = true;
					return;
				}
			}
			if (!asked) return;
			const got = await dayOf(asked);
			if (mine === latest) day = { asked, ...got };
		} catch (e) {
			if (mine === latest) failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		const asked = date;
		// Untracked: what it reads along the way must not make it ask again.
		untrack(() => void load(asked));
	});

	async function move(id: string, status: string) {
		busy = id;
		try {
			await send(id, status);
			toasts.show(APPT.statusDone, 'success');
			attempt++;
		} catch (e) {
			toasts.show(`${APPT.statusFailed} ${message(e)}`, 'danger');
		} finally {
			busy = null;
		}
	}

	/** Steps the shown day by whole days, through the calendar so month ends are right. */
	function step(n: number) {
		const d = fromIso(date);
		if (d) date = toIso(d.add({ days: n }));
	}
</script>

<PageHeader title={APPT.title} description={words.intro}>
	{#snippet actions()}
		<Button icon="table" onclick={() => goto(`${base}/appointments/all`)}>{APPT.allBookings}</Button>
		{#if may('booking_settings:write')}<Button icon="settings" onclick={() => goto(`${base}/appointments/settings`)}>{APPT.settings}</Button>{/if}
		<Write><Button variant="primary" icon="plus" disabled={off} onclick={() => (creating = mayOpen())}>{APPT.newBooking}</Button></Write>
	{/snippet}
</PageHeader>

{#if off}
	<p class="note">{APPT.off}</p>
{:else}
	<div class="bar">
		<div class="date"><JalaliDate id="appt-date" label={APPT.dayPicker} field={{}} bind:value={date} /></div>
		<div class="steps">
			<Button onclick={() => step(-1)}>{APPT.previousDay}</Button>
			<Button onclick={() => (date = toIso(today()))}>{APPT.today}</Button>
			<Button onclick={() => step(1)}>{APPT.nextDay}</Button>
		</div>
	</div>
	{#if week.length && date === toIso(today())}
		<p class="week" data-testid="week-ahead">
			{APPT.more(faDigits(week.length))}
			<Button onclick={() => (date = week[0].date)}>{APPT.goTo(week[0].day_label)}</Button>
		</p>
	{/if}
	{#if shown}<p class="label" data-testid="date-label">{shown.date_label}</p>{/if}

	{#if failure}
		<ErrorPanel message={failure} onretry={() => void attempt++} />
	{:else if !shown}
		{#if date}<Skeleton lines={6} />{/if}
	{:else if shown.providers.length === 0}
		<EmptyState title={words.none} icon="calendar" />
	{:else}
		<div class="columns">
			{#each shown.providers as p (p.id)}
				<section class="column" data-testid="provider-column" aria-labelledby="appt-p-{p.id}">
					<h2 id="appt-p-{p.id}">{p.name}</h2>
					{#each p.bookings as b (b.id)}
						<article class="booking" data-testid="booking-{b.id}">
							<header>
								<strong dir="ltr">{b.start_label} – {b.end_label}</strong>
								<Badge tone={tone(b.status)}>{label(b.status)}</Badge>
							</header>
							<p class="who">{b.name}</p>
							<p class="meta">{b.service}</p>
							<p class="meta" dir="auto">{APPT.phone(b.mobile)}{b.tracking_code ? ` · ${APPT.tracking(b.tracking_code)}` : ''}</p>
							{#if b.status !== 'attended' && reminder(b.reminder)}
								<p class="meta" class:missed={missed(b.reminder)} data-testid="reminder-{b.id}">{reminder(b.reminder)}</p>
							{/if}
							{#if b.allowed.length || b.movable}
<Write>
								<div class="moves">
									{#each b.allowed as s (s)}
										<Button variant={s === 'cancelled' ? 'danger' : 'secondary'} disabled={busy === b.id} onclick={() => move(b.id, s)}>{label(s)}</Button>
									{/each}
									{#if b.movable}
										<Button icon="calendar" disabled={busy === b.id} onclick={() => {
												if (!mayOpen()) return;
												moving = { id: b.id, service: b.service_id, provider: p.id };
												movingOpen = true;
											}}>{APPT.move}</Button>
									{/if}
								</div>
							</Write>
							{/if}
						</article>
					{:else}
						<p class="empty">{APPT.noBookings}</p>
					{/each}
				</section>
			{/each}
		</div>
	{/if}
{/if}

{#if creating && date}
	<NewBooking bind:open={creating} {date} ondone={() => void attempt++} />
{/if}
{#if moving && date}
	<NewBooking bind:open={movingOpen} {date} {moving} ondone={() => void attempt++} />
{/if}

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--space-gap-inline);
	}
	.date {
		flex: 1 1 18rem;
	}
	.steps {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	.week {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
	}
	.label {
		margin: 0 0 var(--space-gap-stack);
		font-weight: 600;
	}
	.columns {
		display: grid;
		gap: var(--space-gap-section);
		grid-template-columns: minmax(0, 1fr);
		align-items: start;
	}
	@media (min-width: 48rem) {
		.columns {
			grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr));
		}
	}
	.column {
		display: grid;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.booking {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.booking header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.who,
	.meta {
		margin: 0.25rem 0 0;
	}
	.who {
		font-weight: 600;
	}
	.meta,
	.empty,
	.note {
		color: var(--color-text-muted);
	}
	.missed {
		color: var(--color-text-default);
		font-weight: 600;
	}
	.moves {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin-block-start: var(--space-gap-stack);
	}
</style>
