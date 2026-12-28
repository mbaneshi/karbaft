<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, deleteEntity, listEntities } from '$lib/api/entities';
	import { Button, ErrorPanel, PageHeader, Select, Skeleton, TextField, toasts } from '$lib/components';
	import { faDigits, latinDigits } from '$lib/components/digits';
	import { toIso, today } from '$lib/components/jalaliCalendar';
	import { jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import JalaliDate from '$lib/widgets/JalaliDate.svelte';
	import { loadDay } from '../data';
	import { CLOSED as T } from '../messages';

	/**
	 * Closing (or specially opening) a day, on the `availability_override`
	 * entity: a date, whom it is for, closed or open. The list below shows
	 * what is still ahead, by Jalali date. The branch is asked only when the
	 * site has more than one.
	 */
	let rows = $state<EntityRow[] | null>(null);
	let branches = $state<EntityRow[]>([]);
	let providers = $state<EntityRow[]>([]);
	let failure = $state('');
	let attempt = $state(0);

	let from = $state<string | null>(null);
	let until = $state<string | null>(null);
	let branch = $state('');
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

	async function load() {
		failure = '';
		try {
			const [o, l, p] = await Promise.all([
				listEntities('availability_override', { limit: 200 }),
				listEntities('location', { limit: 50 }),
				listEntities('provider', { limit: 200 })
			]);
			branches = l.items;
			providers = p.items;
			branch ||= branches[0]?.id ?? '';
			rows = o.items
				.filter((r) => String(r.data.until) >= now)
				.sort((a, b) => String(a.data.from).localeCompare(String(b.data.from)));
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	// What closing that day would leave standing.
	$effect(() => {
		const day = from;
		booked = 0;
		if (!day || day < now || kind !== 'closed') return;
		loadDay(day).then(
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
			await createEntity('availability_override', {
				location: branch,
				...(provider ? { provider } : {}),
				from,
				until: until ?? from,
				kind,
				...(kind === 'open' ? { start: time(start), end: time(end) } : {})
			});
			toasts.show(T.saved, 'success');
			from = until = null;
			attempt++;
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}

	async function remove(r: EntityRow) {
		try {
			await deleteEntity('availability_override', r.id, r.version);
			toasts.show(T.removed, 'success');
		} catch (e) {
			toasts.show(message(e), 'danger');
		}
		attempt++;
	}

	const days = (r: EntityRow) => {
		const a = jalaliDay(String(r.data.from));
		return r.data.until === r.data.from ? a : T.range(a, jalaliDay(String(r.data.until)));
	};
	const whom = (r: EntityRow) => {
		const p = providers.find((x) => x.id === r.data.provider);
		return p ? name(p) : T.all;
	};
</script>

<PageHeader title={T.title} description={T.intro} />

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !rows}
	<Skeleton lines={5} />
{:else}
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

	<section aria-labelledby="closed-list">
		<h2 id="closed-list">{T.list}</h2>
		{#if rows.length}
			<ul>
				{#each rows as r (r.id)}
					<li>
						<span><strong>{days(r)}</strong> · {r.data.kind === 'open' ? T.open : T.closed} · {whom(r)}</span>
						<Write><Button variant="quiet" aria-label={T.removeOf(days(r))} onclick={() => remove(r)}>{T.remove}</Button></Write>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="none">{T.none}</p>
		{/if}
	</section>
{/if}

<style>
	form {
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: 28rem;
		margin-block-end: var(--space-gap-section);
		justify-items: stretch;
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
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
		justify-content: space-between;
		align-items: center;
		gap: var(--space-gap-inline);
		padding-block: 0.5rem;
		border-block-end: 1px solid var(--color-border-default);
	}
	li span {
		overflow-wrap: anywhere;
	}
	.warn {
		margin: 0;
		font-weight: 600;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
	.none {
		color: var(--color-text-muted);
	}
</style>
