<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { deleteEntity, listEntities } from '$lib/api/entities';
	import { Button, ErrorPanel, PageHeader, Skeleton, toasts } from '$lib/components';
	import { toIso, today } from '$lib/components/jalaliCalendar';
	import { jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import { CLOSED as T } from '../messages';
	import CloseDayForm from './CloseDayForm.svelte';

	/** The closed days as drawn by hand: the form, and below it what is still ahead. */
	let rows = $state<EntityRow[] | null>(null);
	let branches = $state<EntityRow[]>([]);
	let providers = $state<EntityRow[]>([]);
	let failure = $state('');
	let attempt = $state(0);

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
	<CloseDayForm {branches} {providers} onsaved={() => void attempt++} />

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
	.none {
		color: var(--color-text-muted);
	}
</style>
