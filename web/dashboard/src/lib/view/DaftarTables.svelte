<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { catalogue, PERM_QUERY, type Table } from '$lib/api/daftar';
	import { EmptyState, ErrorPanel, Link, Ltr, PageHeader, Skeleton, TextField } from '$lib/components';
	import { latinDigits } from '$lib/components/digits';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { BUSINESS_TABLES, DAFTAR, TABLES, tableTitle } from '$lib/messages/daftar';

	/**
	 * Daftar's front page: the business data first, as a compact list with
	 * Persian names, a one-line description and row counts; every system
	 * table under «جزئیات فنی», closed by default. Raw table names appear
	 * only there.
	 */
	let { list = catalogue, who = me }: { list?: typeof catalogue; who?: typeof me } = $props();
	let tables = $state<Table[] | null>(null);
	let perms = $state<string[]>([]);
	let failure = $state('');
	let find = $state('');
	let attempt = $state(0);
	let technicalOpen = $state(false);

	$effect(() => {
		void attempt;
		failure = '';
		Promise.all([list(), who()]).then(
			([c, u]) => {
				tables = c.tables;
				perms = u.perms;
			},
			(e) => (failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});

	const isBusiness = (t: Table) => t.class === 'entity' || BUSINESS_TABLES.includes(t.name);
	const titleOf = (t: Table) => tableTitle(t) ?? t.name;
	const textOf = (t: Table) => t.text ?? TABLES[t.name]?.text ?? '';
	const byTitle = (a: Table, b: Table) => titleOf(a).localeCompare(titleOf(b), 'fa');
	/** Content (the entities) first, then customers, sales and files. */
	const businessOrder = (a: Table, b: Table) =>
		Number(b.class === 'entity') - Number(a.class === 'entity') ||
		(a.class === 'entity' ? byTitle(a, b) : BUSINESS_TABLES.indexOf(a.name) - BUSINESS_TABLES.indexOf(b.name));

	const needle = $derived(latinDigits(find.trim()).toLowerCase());
	const matches = (t: Table) =>
		!needle || [t.name, titleOf(t), textOf(t)].some((s) => s.toLowerCase().includes(needle));
	const business = $derived((tables ?? []).filter((t) => isBusiness(t) && matches(t)).sort(businessOrder));
	const technical = $derived((tables ?? []).filter((t) => !isBusiness(t) && matches(t)).sort(byTitle));
	const technicalTotal = $derived((tables ?? []).filter((t) => !isBusiness(t)).length);

	// A search that only finds system tables opens the technical list.
	$effect(() => {
		if (needle && business.length === 0 && technical.length > 0) technicalOpen = true;
	});
</script>

{#snippet row(t: Table, technical: boolean)}
	<li data-table={t.name}>
		<a class="title" href="{base}/daftar/t/{encodeURIComponent(t.name)}">{#if tableTitle(t)}{tableTitle(t)}{:else}<Ltr code text={t.name} />{/if}</a>
		{#if technical}<span class="name"><Ltr code text={t.name} /></span>{/if}
		<span class="text">{textOf(t)}</span>
		<span class="count">{DAFTAR.rows(t.rows)}</span>
		<span class="mode" class:edit={t.editable}>{t.editable ? DAFTAR.editable : DAFTAR.readOnly}</span>
	</li>
{/snippet}

<PageHeader title={DAFTAR.title} description={DAFTAR.intro}>
	{#snippet actions()}
		{#if allowed(perms, PERM_QUERY)}<Link href="{base}/daftar/query">{DAFTAR.query.title}</Link>{/if}
	{/snippet}
</PageHeader>

{#if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !tables}
	<Skeleton lines={6} />
{:else}
	<div class="find">
		<TextField id="daftar-find" type="search" label={DAFTAR.findTable} bind:value={find} />
	</div>
	{#if needle && business.length === 0 && technical.length === 0}
		<EmptyState title={DAFTAR.noTables} icon="table" />
	{:else}
		<section aria-labelledby="daftar-business">
			<h2 id="daftar-business">{DAFTAR.business}</h2>
			<p class="hint">{DAFTAR.businessHint}</p>
			{#if business.length}
				<ul class="tables">
					{#each business as t (t.name)}{@render row(t, false)}{/each}
				</ul>
			{:else if !needle}
				<p class="hint">{DAFTAR.noBusiness}</p>
			{/if}
		</section>
		{#if technical.length}
			<details class="technical" bind:open={technicalOpen}>
				<summary><span class="summary-title">{DAFTAR.technical}</span> <span class="hint">{DAFTAR.technicalHint(technicalTotal)}</span></summary>
				<ul class="tables">
					{#each technical as t (t.name)}{@render row(t, true)}{/each}
				</ul>
			</details>
		{/if}
	{/if}
{/if}

<style>
	.find {
		max-inline-size: 24rem;
	}
	h2 {
		margin: var(--space-gap-stack) 0 0;
		font-size: var(--font-size-lg);
	}
	.hint {
		margin: 0.25rem 0 0.75rem;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
		font-weight: 400;
	}
	.tables {
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		overflow: hidden;
	}
	.tables li {
		position: relative;
		display: grid;
		grid-template-columns: minmax(10rem, 14rem) 1fr auto auto;
		grid-template-areas: 'title text count mode';
		align-items: center;
		gap: 0.25rem var(--space-gap-inline);
		padding: 0.375rem var(--space-inset-card);
		min-block-size: var(--size-touch);
		font-size: var(--font-size-sm);
	}
	.technical .tables li {
		grid-template-columns: minmax(10rem, 14rem) minmax(8rem, 12rem) 1fr auto auto;
		grid-template-areas: 'title name text count mode';
	}
	.tables li + li {
		border-block-start: 1px solid var(--color-border-default);
	}
	.tables li:hover {
		background: var(--color-surface-hover);
	}
	.tables li:has(.title:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.title {
		grid-area: title;
		font-weight: 600;
		font-size: var(--font-size-md);
		color: var(--color-text-brand);
		text-decoration: none;
	}
	.title:focus-visible {
		outline: none;
	}
	/* The title is the link; its ::after covers the row, so the row is the target. */
	.title::after {
		content: '';
		position: absolute;
		inset: 0;
	}
	.name {
		grid-area: name;
		min-inline-size: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--color-text-muted);
	}
	.text {
		grid-area: text;
		min-inline-size: 0;
		color: var(--color-text-muted);
	}
	.count {
		grid-area: count;
		white-space: nowrap;
		color: var(--color-text-muted);
	}
	.mode {
		grid-area: mode;
		white-space: nowrap;
		padding: 0 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.mode.edit {
		color: var(--color-text-default);
		border-color: var(--color-state-success);
	}
	.technical {
		margin-block-start: var(--space-gap-stack);
	}
	.technical summary {
		cursor: pointer;
		padding-block: 0.5rem;
		min-block-size: var(--size-touch);
	}
	.technical summary:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
		border-radius: var(--radius-control);
	}
	.summary-title {
		font-weight: 700;
		font-size: var(--font-size-lg);
	}
	.technical .hint {
		display: block;
		margin-inline-start: 1.25rem;
	}
	@media (max-width: 40rem) {
		.tables li,
		.technical .tables li {
			grid-template-columns: 1fr auto;
			grid-template-areas:
				'title mode'
				'name name'
				'text text'
				'count count';
			padding-block: 0.5rem;
		}
	}
</style>
