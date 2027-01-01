<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { COMMA } from '$lib/i18n';
	import { runCommand } from '$lib/api/commands';
	import { Button, Checkbox, ErrorPanel, Link, Select, Skeleton, TextField, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { base } from '$app/paths';
	import { HOURS } from '../messages';
	import { asTime, byName, fromHours, losses, type Hours, type HoursResult, type Loss, type Range, WEEK } from './hours';

	/**
	 * The weekly bookable hours in one step (`appointment.hours.set`): open
	 * days and one or two ranges, for every doctor or one. It asks first
	 * (`check_only`): when a doctor's own hours would be replaced or bookings
	 * fall outside, the owner is told and confirms. No booking is cancelled.
	 */
	let { run = runCommand }: { run?: typeof runCommand } = $props();
	let hours = $state<Hours | null>(null);
	let failure = $state('');
	let doctor = $state('');
	let days = $state<Record<string, boolean>>({});
	let ranges = $state([
		{ start: '', end: '' },
		{ start: '', end: '' }
	]);
	let busy = $state(false);
	let error = $state('');
	/** The ticked days the booking settings keep closed, by name. */
	let closed = $state('');
	/** The first of them, to link its box in the closed-days setting. */
	let closedDay = $state('');
	let warning = $state<HoursResult | null>(null);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	/** What the form showed last, to tell the owner's changes from the unseen. */
	let shown = fromHours(null, '');
	/** What a save would change that the form did not show. */
	let lost = $state<Loss[]>([]);
	/** Plain on purpose: `load` runs in an effect and must not depend on what it sets. */
	let loaded = false;

	const dayNames = (list: string[]) => list.map((d) => HOURS.weekdays[WEEK.indexOf(d as (typeof WEEK)[number])]).join(COMMA);
	const times = (list: Range[]) =>
		list
			.filter((r) => r.start || r.end)
			.map((r) => HOURS.between(faDigits(r.start), faDigits(r.end)))
			.join(HOURS.and);

	/** Show the chosen doctor's hours (or, for all, the first doctor's). */
	function show() {
		const form = fromHours(hours, doctor);
		shown = structuredClone(form);
		days = form.days;
		ranges = form.ranges;
		warning = null;
		error = closed = '';
	}

	async function load() {
		failure = '';
		try {
			hours = await run<Hours>('appointment.hours.get', {});
			// Where doctors differ, "all" would overwrite what is not on screen.
			if (!loaded && !hours.same && hours.providers.length > 1) doctor = byName(hours)[0].id;
			loaded = true;
			show();
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void load();
	});

	const uneven = $derived.by(() => {
		if (!hours) return false;
		if (!doctor && !hours.same) return true;
		return fromHours(hours, doctor).uneven;
	});

	const input = () => ({
		...(doctor ? { provider: doctor } : {}),
		days: WEEK.filter((d) => days[d]),
		ranges: ranges
			.filter((r) => r.start.trim() || r.end.trim())
			.map((r) => ({ start: asTime(r.start), end: asTime(r.end) }))
	});

	/** An edit after a warning needs a new question. */
	const edited = () => {
		warning = null;
		error = closed = '';
	};

	async function save(confirmed: boolean) {
		busy = true;
		error = closed = '';
		try {
			if (!confirmed) {
				const out = await run<HoursResult>('appointment.hours.set', { ...input(), check_only: true });
				if (out.closed_days.length > 0) {
					closedDay = out.closed_days[0];
					closed = HOURS.closed(dayNames(out.closed_days));
					return;
				}
				lost = losses(hours!, doctor, shown, input());
				if (lost.length > 0 || out.bookings_outside > 0) {
					warning = out;
					return;
				}
			}
			await run('appointment.hours.set', input());
			toasts.show(HOURS.saved, 'success');
			await load();
		} catch (e) {
			const invalid = e instanceof Problem && e.status === 422;
			if (invalid) error = HOURS.invalid;
			else toasts.show(message(e), 'danger');
		} finally {
			busy = false;
		}
	}
</script>

<section class="card" aria-labelledby="wh-title">
	<h2 id="wh-title">{HOURS.title}</h2>
	{#if failure}
		<ErrorPanel message={failure} onretry={load} />
	{:else if !hours}
		<Skeleton lines={5} />
	{:else if hours.providers.length === 0}
		<p class="note">{HOURS.noDoctors}</p>
	{:else}
		<p class="note">{HOURS.intro}</p>
		{#if hours.extra_openings > 0}
			<p class="problem" role="note">
				{HOURS.openings(faDigits(hours.extra_openings))}
				<Link href="{base}/appointments/closed">{HOURS.toOverrides}</Link>
				<Link href="{base}/e/availability_rule">{HOURS.toRules}</Link>
			</p>
		{/if}
		{#if hours.inactive_with_hours > 0}
			<p class="note">{HOURS.inactive(faDigits(hours.inactive_with_hours))}</p>
		{/if}
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void save(false);
			}}
			oninput={edited}
		>
			{#if hours.providers.length > 1}
				<Select
					id="wh-doctor"
					label={HOURS.who}
					bind:value={doctor}
					placeholder={HOURS.everyone}
					options={[{ value: '', label: HOURS.everyone }, ...hours.providers.map((p) => ({ value: p.id, label: p.name }))]}
					onchange={show}
				/>
			{/if}
			{#if doctor && !hours.same}
				<p class="note">{HOURS.others(hours.providers.find((p) => p.id === doctor)?.name ?? '')}</p>
			{/if}
			{#if uneven}<p class="note">{HOURS.uneven}</p>{/if}
			<fieldset>
				<legend>{HOURS.days}</legend>
				<div class="days">
					{#each WEEK as d, i (d)}
						<Checkbox id="wh-{d}" label={HOURS.weekdays[i]} bind:checked={days[d]} onchange={edited} />
					{/each}
				</div>
			</fieldset>
			{#each ranges as range, i (i)}
				<fieldset class="range">
					<legend>{i === 0 ? HOURS.first : HOURS.second}</legend>
					<TextField id="wh-start-{i}" label={HOURS.from} bind:value={range.start} dir="ltr" inputmode="numeric" placeholder="16:00" />
					<TextField id="wh-end-{i}" label={HOURS.to} bind:value={range.end} dir="ltr" inputmode="numeric" placeholder="20:00" />
				</fieldset>
			{/each}
			{#if error}<p class="problem" role="alert">{error}</p>{/if}
			{#if closed}
				<p class="problem" role="alert">
					{closed}
					<Link href="#f-closed_weekdays-{closedDay}">{HOURS.toClosedDays}</Link>
					<Link href="{base}/e/provider">{HOURS.toDoctors}</Link>
				</p>
			{/if}
			{#if warning}
				<div class="problem" role="alert">
					{#each lost as l (l.name)}
						{#if l.closes.length}<p>{HOURS.closes(dayNames(l.closes), l.name)}</p>{/if}
						{#if l.opens.length}<p>{HOURS.opens(dayNames(l.opens), l.name)}</p>{/if}
						{#each l.times as t (t.from)}
							<p>{HOURS.moves(l.name, dayNames(t.days), times(t.from), times(input().ranges))}</p>
						{/each}
					{/each}
					{#if warning.bookings_outside > 0}
						<p>{HOURS.outside(faDigits(warning.bookings_outside))}</p>
					{/if}
				</div>
				<Button variant="primary" disabled={busy} onclick={() => save(true)}>{HOURS.confirm}</Button>
			{:else}
				<Button variant="primary" type="submit" disabled={busy}>{HOURS.save}</Button>
			{/if}
		</form>
		<p class="note">{HOURS.pageText} <Link href="{base}/e/page">{HOURS.toPages}</Link></p>
	{/if}
</section>

<style>
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	form {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-stack);
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
	}
	.days {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack);
	}
	.range {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
	}
	.problem {
		color: var(--color-state-danger);
	}
	.problem p {
		margin: 0;
	}
</style>
