<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, Dialog, TextField, Toggle, toasts } from '$lib/components';
	import { latinDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { book, findSlots, type SlotsOut } from './data';
	import { APPT } from './messages';

	/**
	 * A booking made by staff: service, doctor, a free time (the staff view of
	 * `appointment.find_slots`), then the patient's name and mobile. Each
	 * attempt carries a fresh idempotency key, so a double click books once.
	 */
	let { open = $bindable(false), date, ondone }: { open?: boolean; date: string; ondone: () => void } = $props();

	let services = $state<SlotsOut['services']>([]);
	let providers = $state<SlotsOut['providers']>([]);
	let anyProvider = $state(false);
	let slots = $state<SlotsOut['slots']>([]);
	let service = $state('');
	let provider = $state('');
	let start = $state('');
	let name = $state('');
	let mobile = $state('');
	let notify = $state(false);
	let busy = $state(false);
	let failure = $state('');

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function guard<T>(f: () => Promise<T>): Promise<T | undefined> {
		failure = '';
		try {
			return await f();
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void guard(async () => {
			services = (await findSlots({})).services;
		});
	});

	async function pickService(id: string) {
		service = id;
		provider = '';
		start = '';
		slots = [];
		const r = await guard(() => findSlots({ service: id }));
		providers = r?.providers ?? [];
		anyProvider = r?.any_provider ?? false;
	}

	async function pickProvider(id: string) {
		provider = id;
		start = '';
		const r = await guard(() => findSlots({ service, provider: id, day: date }));
		slots = r?.slots ?? [];
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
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

	const ready = $derived(!!service && !!provider && !!start && !!name.trim() && !!mobile.trim());
</script>

<Dialog bind:open title={APPT.dialogTitle}>
	<form id="appt-new" class="form" onsubmit={save}>
		<fieldset>
			<legend>{APPT.service}</legend>
			<div class="chips">
				{#each services as s (s.id)}
					<Button variant={service === s.id ? 'primary' : 'secondary'} aria-pressed={service === s.id} onclick={() => pickService(s.id)}>{s.name}</Button>
				{:else}
					<p class="muted">{APPT.noServices}</p>
				{/each}
			</div>
		</fieldset>
		<fieldset>
			<legend>{APPT.provider}</legend>
			<div class="chips">
				{#each providers as p (p.id)}
					<Button variant={provider === p.id ? 'primary' : 'secondary'} aria-pressed={provider === p.id} onclick={() => pickProvider(p.id)}>{p.name}</Button>
				{/each}
				{#if anyProvider}
					<Button variant={provider === 'any' ? 'primary' : 'secondary'} aria-pressed={provider === 'any'} onclick={() => pickProvider('any')}>{APPT.anyProvider}</Button>
				{:else if !service}
					<p class="muted">{APPT.pickService}</p>
				{/if}
			</div>
		</fieldset>
		<fieldset>
			<legend>{APPT.time}</legend>
			<div class="chips">
				{#each slots as s (s.start)}
					<Button variant={start === s.start ? 'primary' : 'secondary'} aria-pressed={start === s.start} onclick={() => (start = s.start)}>{s.label}</Button>
				{:else}
					<p class="muted">{provider ? APPT.noSlots : service ? APPT.pickProvider : ''}</p>
				{/each}
			</div>
		</fieldset>
		<TextField id="appt-name" label={APPT.patientName} bind:value={name} required />
		<TextField id="appt-mobile" label={APPT.mobile} type="tel" dir="ltr" bind:value={mobile} required />
		<Toggle id="appt-notify" label={APPT.notify} bind:checked={notify} />
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (open = false)}>{APPT.cancel}</Button>
		<Button type="submit" form="appt-new" variant="primary" loading={busy} disabled={!ready}>{APPT.save}</Button>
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
	.muted {
		margin: 0;
		color: var(--color-text-muted);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
