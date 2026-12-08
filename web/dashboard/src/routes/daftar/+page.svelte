<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { catalogue, PERM_QUERY, type Table, type TableClass } from '$lib/api/daftar';
	import { Badge, EmptyState, ErrorPanel, Link, Ltr, PageHeader, Skeleton, TextField } from '$lib/components';
	import { latinDigits } from '$lib/components/digits';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { DAFTAR, TABLES, tableTitle } from '$lib/messages/daftar';

	/** Daftar's front page: every table, grouped by class, with a name filter. */
	let tables = $state<Table[] | null>(null);
	let perms = $state<string[]>([]);
	let failure = $state('');
	let find = $state('');
	let attempt = $state(0);

	$effect(() => {
		void attempt;
		failure = '';
		Promise.all([catalogue(), me()]).then(
			([c, u]) => {
				tables = c.tables;
				perms = u.perms;
			},
			(e) => (failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});

	const CLASSES: TableClass[] = ['entity', 'infrastructure', 'personal'];
	const needle = $derived(latinDigits(find.trim()).toLowerCase());
	const shown = $derived(
		(tables ?? []).filter((t) => !needle || t.name.toLowerCase().includes(needle) || (tableTitle(t) ?? '').toLowerCase().includes(needle))
	);
	const groups = $derived(CLASSES.map((c) => ({ cls: c, items: shown.filter((t) => t.class === c) })).filter((g) => g.items.length));
</script>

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
	{#if groups.length === 0}
		<EmptyState title={DAFTAR.noTables} icon="table" />
	{/if}
	{#each groups as g (g.cls)}
		<section aria-labelledby="cls-{g.cls}">
			<h2 id="cls-{g.cls}">{DAFTAR.classes[g.cls]}</h2>
			<p class="hint">{DAFTAR.classHints[g.cls]}</p>
			<ul class="tables">
				{#each g.items as t (t.name)}
					{@const title = tableTitle(t)}
					<li data-table={t.name} class="card">
						<!-- The title is the link; its ::after covers the whole card, so the card is the target. -->
						<a class="title" href="{base}/daftar/t/{encodeURIComponent(t.name)}">{#if title}{title}{:else}<Ltr code text={t.name} />{/if}</a>
						{#if TABLES[t.name] && t.class !== 'entity'}<span class="text">{TABLES[t.name].text}</span>{/if}
						<span class="meta">
							{#if title}<Ltr code text={t.name} />{/if}
							<span>{DAFTAR.rows(t.rows)}</span>
						</span>
						<span class="badges">
							{#if t.editable}<Badge tone="success">{DAFTAR.editable}</Badge>{:else}<Badge>{DAFTAR.readOnly}</Badge>{/if}
						</span>
					</li>
				{/each}
			</ul>
		</section>
	{/each}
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
	}
	.tables {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		gap: var(--space-gap-inline);
	}
	.card {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding: 0.75rem var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		transition: border-color var(--motion-fast), background var(--motion-fast);
	}
	.card:hover {
		border-color: var(--color-border-strong);
		background: var(--color-surface-hover);
	}
	.card:has(.title:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.title {
		display: flex;
		align-items: center;
		min-block-size: var(--size-touch);
		font-weight: 700;
		color: var(--color-text-brand);
		text-decoration: none;
	}
	.title:focus-visible {
		outline: none;
	}
	.title::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: var(--radius-card);
	}
	.text {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.meta,
	.badges {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
