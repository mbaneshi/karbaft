<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity } from '$lib/api/entities';
	import { Button, Select, TextField, toasts } from '$lib/components';
	import { faDigits, latinDigits } from '$lib/components/digits';
	import { toIso, today } from '$lib/components/jalaliCalendar';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import JalaliDate from '$lib/widgets/JalaliDate.svelte';
	import { loadDay } from '../data';
	import { CLOSED as T } from '../messages';

	/**
	 * Closing (or specially opening) a day, on the `availability_override`
	 * entity: a date, whom it is for, closed or open. The branch is asked only
	 * when the site has more than one.
	 */
	let {
		branches,
		providers,
		onsaved,
		send = createEntity,
		dayOf = loadDay
	}: { branches: EntityRow[]; providers: EntityRow[]; onsaved: () => void; send?: typeof createEntity; dayOf?: typeof loadDay } = $props();

	let from = $state<string | null>(null);
	let until = $state<string | null>(null);
	// svelte-ignore state_referenced_locally
	let branch = $state(branches[0]?.id ?? '');
	let provider = $state('');
	let kind = $state('closed');
	let start = $state('');
	let end = $state('');
	let error = $state('');
	let busy = $state(false);
	let booked = $state(0);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const now = toIso(today()) ?? '';
	const name = (r: EntityRow) => String(r.data.name ?? r.id);

	// What closing that day would leave standing.
	$effect(() => {
		const day = from;
		booked = 0;
		if (!day || day < now || kind !== 'closed') return;
		dayOf(day).then(
			(d) => {
				if (day === from)
					booked = d.providers
						.filter((p) => !provider || p.id === provider)
						.reduce((n, p) => n + p.bookings.filter((b) => b.status !== 'cancelled').length, 0);
			},
			() => {}
		);
	});

	const time = (v: string) => latinDigits(v.trim());

	function problem(): string {
		if (!from) return T.pickDay;
		if (from < now) return T.past;
		if (until && until < from) return T.order;
		if (kind === 'open' && (!time(start) || !time(end))) return T.times;
		return '';
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = problem();
		if (error || !from) return;
		busy = true;
		try {
			await send('availability_override', {
				location: branch,
				...(provider ? { provider } : {}),
				from,
				until: until ?? from,
				kind,
				...(kind === 'open' ? { start: time(start), end: time(end) } : {})
			});
			toasts.show(T.saved, 'success');
			from = until = null;
			onsaved();
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

<Write><form onsubmit={save} novalidate>
	<JalaliDate id="closed-from" label={T.from} field={{}} bind:value={from} />
	<JalaliDate id="closed-until" label={T.until} field={{}} bind:value={until} />
	<Select id="closed-kind" label={T.kind} bind:value={kind} options={[{ value: 'closed', label: T.closed }, { value: 'open', label: T.open }]} />
	{#if kind === 'open'}
		<TextField id="closed-start" label={T.start} bind:value={start} />
		<TextField id="closed-end" label={T.end} bind:value={end} />
	{/if}
	<Select id="closed-who" label={T.who} bind:value={provider} options={[{ value: '', label: T.all }, ...providers.map((p) => ({ value: p.id, label: name(p) }))]} />
	{#if branches.length > 1}
		<Select id="closed-branch" label={T.branch} bind:value={branch} options={branches.map((b) => ({ value: b.id, label: name(b) }))} />
	{/if}
	{#if booked}<p class="warn" role="status">{T.booked(faDigits(booked))}</p>{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
	<Button type="submit" variant="primary" loading={busy}>{T.save}</Button>
</form></Write>

<style>
	form {
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: 28rem;
		margin-block-end: var(--space-gap-section);
		justify-items: stretch;
	}
	.warn {
		margin: 0;
		font-weight: 600;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
