<script lang="ts">
	import { base } from '$app/paths';
	import { Button, EmptyState, ErrorPanel, Link, NumberField, Select, Skeleton, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { Problem } from '$lib/api';
	import { CHARGES } from '../../routes/charges/messages';
	import type { EntityRow } from '$lib/types';
	import { listUpTo } from '../../routes/shop/data';
	import { message, money, run } from '../../routes/charges/logic';
	import { headingOf, parseTable } from '../../routes/charges/table';

	/** Units 1 to N at once, then tenants and leases from a pasted table. */
	let { list = listUpTo, send = run }: { list?: typeof listUpTo; send?: typeof run } = $props();
	let buildings = $state<EntityRow[] | null>(null);
	let building = $state('');
	let failure = $state('');
	let attempt = $state(0);
	let first = $state<number | null>(1);
	let last = $state<number | null>(null);
	let text = $state('');
	let error = $state('');
	let refused = $state<Record<number, string>>({});
	let busy = $state(false);

	async function start() {
		failure = '';
		try {
			buildings = (await list('charges_building')).items;
			building ||= buildings[0]?.id ?? '';
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void attempt;
		void start();
	});

	const rows = $derived(parseTable(text));
	const heading = $derived(headingOf(text));
	const bad = $derived(rows.some((r) => r.problem !== null));
	const words = (code: string) => (CHARGES.errors as Record<string, string>)[code] ?? code;

	async function units() {
		busy = true;
		error = '';
		try {
			const got = await send<{ added: number }>('charges.setup.units', { building, from: first, to: last });
			toasts.show(CHARGES.unitsMade(faDigits(got.added)), 'success');
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}

	async function save() {
		busy = true;
		error = '';
		refused = {};
		try {
			const got = await send<{ added: number }>('charges.setup.leases', { building, rows: rows.map((r) => r.row) });
			toasts.show(CHARGES.imported(faDigits(got.added)), 'success');
			text = '';
		} catch (e) {
			// `/rows/{i}/{field}`: mark the line it came from.
			const found = e instanceof Problem ? Object.entries(e.error_codes ?? {}) : [];
			for (const [pointer, code] of found) {
				const at = /^\/rows\/(\d+)\/(\w+)/.exec(pointer);
				if (at) refused[rows[Number(at[1])].line] = words(at[2] === 'phone' ? 'phone' : code);
			}
			error = Object.keys(refused).length > 0 ? CHARGES.badRows : message(e);
		} finally {
			busy = false;
		}
	}
</script>

<p><Link href={`${base}/charges`}>{CHARGES.title}</Link></p>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if buildings === null}
	<Skeleton />
{:else if buildings.length === 0}
	<EmptyState title={CHARGES.noBuilding} text={CHARGES.noBuildingText} icon="empty">
		{#snippet action()}<Link href={`${base}/e/charges_building/new`}>{CHARGES.addBuilding}</Link>{/snippet}
	</EmptyState>
{:else}
	{#if buildings.length > 1}
		<Select id="setup-building" label={CHARGES.building} bind:value={building} options={buildings.map((b) => ({ value: b.id, label: String(b.data.title ?? b.id) }))} />
	{/if}
	<h2>{CHARGES.setupUnits}</h2>
	<div class="row">
		<NumberField id="setup-from" label={CHARGES.fromUnit} bind:value={first} min={1} steppers={false} />
		<NumberField id="setup-to" label={CHARGES.toUnit} bind:value={last} min={1} steppers={false} />
		<Button variant="primary" loading={busy} disabled={!first || !last} onclick={units}>{CHARGES.makeUnits}</Button>
	</div>

	<h2>{CHARGES.setupLeases}</h2>
	<p id="paste-hint">{CHARGES.pasteHint}</p>
	<label for="setup-table">{CHARGES.table}</label>
	<textarea id="setup-table" rows="8" dir="auto" aria-describedby="paste-hint" bind:value={text} oninput={() => (refused = {})}></textarea>
	{#if heading}
		<p role="status">{CHARGES.headingRead(heading)}</p>
	{/if}
	{#if rows.length > 0}
		<ol>
			{#each rows as r (r.line)}
				<li>
					<span>
						<strong>{CHARGES.unit(faDigits(r.row.unit))}</strong> · {r.row.name}
						{#if r.row.phone}· <bdi dir="ltr">{r.row.phone}</bdi>{/if}
						{#if r.row.rent_rial}· {money(r.row.rent_rial)}{/if}
					</span>
					{#if r.problem || refused[r.line]}
						<span class="error">{CHARGES.row(faDigits(r.line))}: {r.problem ? words(r.problem) : refused[r.line]}</span>
					{/if}
				</li>
			{/each}
		</ol>
		<Button variant="primary" loading={busy} disabled={bad} onclick={save}>{CHARGES.importRows(faDigits(rows.length))}</Button>
	{/if}
	{#if error}<p class="error" role="alert">{error}</p>{/if}
{/if}

<style>
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--space-gap-inline);
	}
	textarea {
		display: block;
		inline-size: 100%;
		padding: var(--space-gap-inline);
		font: inherit;
		color: var(--color-text-default);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
	}
	ol {
		list-style: none;
		padding: 0;
	}
	li {
		display: flex;
		flex-direction: column;
		padding-block: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
