<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, Dialog, ErrorLine, LoadState, TextField, Toggle, toasts } from '$lib/components';
	import { latinDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import JalaliDate from '$lib/widgets/JalaliDate.svelte';
	import { book, findSlots, reschedule, type SlotsOut } from './data';
	import { APPT } from './messages';

	/**
	 * A booking made by staff: service, doctor, day, a free time (the staff
	 * view of `appointment.find_slots`), then the patient's name and mobile.
	 * With `moving`, the same picker moves an existing booking instead
	 * (`appointment.reschedule`): its service is fixed and the patient is
	 * already known. Each attempt carries a fresh idempotency key, so a
	 * double click books (or moves) once.
	 */
	let {
		open = $bindable(false),
		date,
		ondone,
		moving = null
	}: {
		open?: boolean;
		date: string;
		ondone: () => void;
		moving?: { id: string; service: string; provider: string } | null;
	} = $props();

	/** Null until the server answers: nothing is called none before that. */
	let services = $state<SlotsOut['services'] | null>(null);
	let providers = $state<SlotsOut['providers']>([]);
	let anyProvider = $state(false);
	let slots = $state<SlotsOut['slots'] | null>(null);
	/** Why the services did not come. */
	let unread = $state('');
	let service = $state('');
	let provider = $state('');
	let start = $state('');
	// svelte-ignore state_referenced_locally
	let day = $state<string | null>(date);
	let name = $state('');
	let mobile = $state('');
	let notify = $state(false);
	let busy = $state(false);
	let failure = $state('');
	/** The site's own term for whom a booking is with (booking settings). */
	let label = $state<string | undefined>(undefined);
	const words = $derived(APPT.words(label));

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function guard<T>(f: () => Promise<T>): Promise<T | undefined> {
		failure = '';
		try {
			return await f();
		} catch (e) {
			failure = message(e);
		}
	}

	async function readServices() {
		unread = '';
		try {
			const first = await findSlots({});
			services = first.services;
			label = first.provider_label;
			if (moving) {
				await pickService(moving.service);
				provider = moving.provider;
			}
		} catch (e) {
			unread = message(e);
		}
	}
	$effect(() => {
		void readServices();
	});

	// The free times follow the chosen service, provider and day.
	$effect(() => {
		const [s, p, d] = [service, provider, day];
		start = '';
		slots = null;
		if (!s || !p || !d) return;
		void guard(async () => {
			slots = (await findSlots({ service: s, provider: p, day: d })).slots;
		});
	});

	async function pickService(id: string) {
		service = id;
		provider = '';
		const r = await guard(() => findSlots({ service: id }));
		providers = r?.providers ?? [];
		anyProvider = !moving && (r?.any_provider ?? false);
	}

	function pickProvider(id: string) {
		provider = id;
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		if (moving) {
			const target = moving.id;
			const m = await guard(() => reschedule({ booking: target, start, provider }));
			busy = false;
			if (!m) return;
			toasts.show(m.tracking_code ? APPT.moved(m.tracking_code) : APPT.movedPlain, 'success');
			open = false;
			ondone();
			return;
		}
		const r = await guard(() =>
			book({
				service,
				provider: provider === 'any' ? undefined : provider,
				start,
				name: name.trim(),
				mobile: latinDigits(mobile).replace(/\s+/g, ''),
				notify
			})
		);
		busy = false;
		if (!r) return;
		toasts.show(r.tracking_code ? APPT.booked(r.tracking_code) : APPT.bookedPlain, 'success');
		open = false;
		ondone();
	}

	const ready = $derived(!!service && !!provider && !!start && (!!moving || (!!name.trim() && !!mobile.trim())));
</script>

<Dialog bind:open title={moving ? APPT.moveTitle : APPT.dialogTitle}>
	<form id="appt-new" class="form" onsubmit={save}>
		<fieldset hidden={!!moving}>
			<legend>{APPT.service}</legend>
			<div class="chips">
				<LoadState value={services} error={unread} onretry={readServices} emptyTitle={APPT.noServices} small>
					{#snippet children(services)}
						{#each services as s (s.id)}
							<Button variant={service === s.id ? 'primary' : 'secondary'} aria-pressed={service === s.id} onclick={() => pickService(s.id)}>{s.name}</Button>
						{/each}
					{/snippet}
				</LoadState>
			</div>
		</fieldset>
		<fieldset>
			<legend>{words.provider}</legend>
			<div class="chips">
				{#each providers as p (p.id)}
					<Button variant={provider === p.id ? 'primary' : 'secondary'} aria-pressed={provider === p.id} onclick={() => pickProvider(p.id)}>{p.name}</Button>
				{/each}
				{#if anyProvider}
					<Button variant={provider === 'any' ? 'primary' : 'secondary'} aria-pressed={provider === 'any'} onclick={() => pickProvider('any')}>{words.any}</Button>
				{:else if !service}
					<p class="muted">{APPT.pickService}</p>
				{/if}
			</div>
		</fieldset>
		<JalaliDate id="appt-new-day" label={APPT.dayPicker} field={{}} bind:value={day} />
		<fieldset>
			<legend>{APPT.time}</legend>
			<div class="chips">
				{#if service && provider && day}
					<!-- A refused answer is said once, under the form. -->
					{#if slots || !failure}
						<LoadState value={slots} emptyTitle={APPT.noSlots} small>
							{#snippet children(slots)}
								{#each slots as s (s.start)}
									<Button variant={start === s.start ? 'primary' : 'secondary'} aria-pressed={start === s.start} onclick={() => (start = s.start)}>{s.label}</Button>
								{/each}
							{/snippet}
						</LoadState>
					{/if}
				{:else if service}
					<p class="muted">{words.pick}</p>
				{/if}
			</div>
		</fieldset>
		{#if !moving}
			<TextField id="appt-name" label={APPT.patientName} bind:value={name} required />
			<TextField id="appt-mobile" label={APPT.mobile} type="tel" dir="ltr" bind:value={mobile} required />
			<Toggle id="appt-notify" label={APPT.notify} bind:checked={notify} />
		{/if}
		<ErrorLine message={failure} />
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{APPT.cancel}</Button>
		<Button type="submit" form="appt-new" variant="primary" loading={busy} disabled={!ready}>{moving ? APPT.move : APPT.save}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	fieldset {
		border: 0;
		margin: 0;
		padding: 0;
		min-inline-size: 0;
	}
	legend {
		font-weight: 600;
		padding: 0;
		margin-block-end: 0.25rem;
	}
	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	/* In a row of chips the waiting bar would otherwise have no width. */
	.chips > :global([data-state='waiting']) {
		flex-basis: 100%;
	}
	.muted {
		margin: 0;
		color: var(--color-text-muted);
	}
</style>
