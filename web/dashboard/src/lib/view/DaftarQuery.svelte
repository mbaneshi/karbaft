<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { PERM_QUERY, runQuery, type Cell, type ColumnKind, type QueryResponse, type Row } from '$lib/api/daftar';
	import { Button, EmptyState, ErrorPanel, Field, Link, PageHeader, Skeleton } from '$lib/components';
	import { DataTable, type TableColumn } from '$lib/components/data';
	import { localPage } from '$lib/components/patterns';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { DAFTAR } from '$lib/messages/daftar';

	/**
	 * The read-only query box (`data:query`, people only; spec Part 4). The
	 * server runs one SELECT/WITH/EXPLAIN on a read-only connection with a
	 * 2-second timeout and a 1,000-row cap, and records the query (literals
	 * stripped) as an event before it runs; the event number is shown.
	 */
	let { who = me, ask = runQuery }: { who?: typeof me; ask?: typeof runQuery } = $props();
	let permitted = $state<boolean | null>(null);
	let sql = $state('');
	let busy = $state(false);
	let failure = $state('');
	let result = $state<QueryResponse | null>(null);
	let run = $state(0);

	$effect(() => {
		who().then(
			(u) => (permitted = allowed(u.perms, PERM_QUERY)),
			() => (permitted = false)
		);
	});

	function kindOf(values: unknown[]): ColumnKind {
		const v = values.find((x) => x !== null && x !== undefined);
		if (typeof v === 'number') return values.every((x) => x === null || Number.isInteger(x)) ? 'integer' : 'real';
		if (typeof v === 'boolean') return 'boolean';
		if (typeof v === 'object') return 'json';
		return 'text';
	}

	const columns = $derived.by((): TableColumn[] => {
		if (!result) return [];
		const r = result;
		return r.columns.map((name, i) => ({
			// keys must be unique even when two result columns share a name
			key: `${i}`,
			label: name,
			kind: kindOf(r.rows.map((row) => row[i])),
			sortable: true,
			mask: 'visible' as const
		}));
	});
	const rows = $derived<Row[]>(
		(result?.rows ?? []).map((values, ri) => ({
			key: String(ri),
			version: null,
			cells: Object.fromEntries(values.map((v, ci) => [String(ci), { state: 'value', value: v } as Cell]))
		}))
	);

	async function submit(e?: Event) {
		e?.preventDefault();
		if (busy) return;
		if (!sql.trim()) {
			failure = DAFTAR.query.empty;
			return;
		}
		busy = true;
		failure = '';
		try {
			result = await ask(sql);
			run++;
		} catch (err) {
			result = null;
			failure = err instanceof Problem ? problemMessage(err) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) void submit(e);
	}
</script>

{#if permitted === false}
	<PageHeader title={DAFTAR.query.title} />
	<ErrorPanel title={DAFTAR.forbidden} message={DAFTAR.forbiddenText} />
{:else if permitted === null}
	<Skeleton lines={4} />
{:else}
	<PageHeader title={DAFTAR.query.title} description={DAFTAR.query.intro}>
		{#snippet actions()}<Link href="{base}/daftar">{DAFTAR.back}</Link>{/snippet}
	</PageHeader>

	<form class="box" onsubmit={submit}>
		<Field id="daftar-sql" label={DAFTAR.query.sql} hint={DAFTAR.query.sqlHint} error={failure || undefined}>
			{#snippet control({ id, describedby, invalid })}
				<textarea
					{id}
					class="kit-input sql"
					dir="ltr"
					rows="6"
					spellcheck="false"
					autocomplete="off"
					aria-describedby={describedby}
					aria-invalid={invalid || undefined}
					bind:value={sql}
					{onkeydown}
				></textarea>
			{/snippet}
		</Field>
		<div><Button type="submit" variant="primary" loading={busy}>{DAFTAR.query.run}</Button></div>
	</form>

	{#if result}
		<section class="result" aria-labelledby="q-result">
			<h2 id="q-result">{DAFTAR.query.results}</h2>
			<p class="facts" role="status">
				<span data-testid="summary">{DAFTAR.query.summary(result.rows.length, result.elapsed_ms)}</span>
				<span data-testid="event">{DAFTAR.query.event(result.event_seq)}</span>
			</p>
			{#if result.truncated}<p class="truncated" role="alert">{DAFTAR.query.truncated}</p>{/if}
			{#if result.rows.length === 0}
				<EmptyState title={DAFTAR.query.noRows} icon="table" />
			{:else}
				{#key run}
					<DataTable label={DAFTAR.query.results} {columns} load={async (q) => localPage(rows, q)} pageSize={50} />
				{/key}
			{/if}
		</section>
	{/if}
{/if}

<style>
	.box {
		display: flex;
		flex-direction: column;
		max-inline-size: var(--size-measure-text);
	}
	.sql {
		font-family: ui-monospace, monospace;
		padding-block: 0.5rem;
		resize: vertical;
		text-align: left;
	}
	.result h2 {
		font-size: var(--font-size-lg);
		margin: var(--space-gap-stack) 0 0.25rem;
	}
	.facts {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin: 0 0 0.5rem;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.truncated {
		margin: 0 0 0.5rem;
		color: var(--color-state-warning);
	}
</style>
