<script lang="ts">
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { catalogue, PERM_QUERY, type Table, type TableClass } from '$lib/api/daftar';
	import { Badge, EmptyState, ErrorPanel, Link, PageHeader, Skeleton, TextField } from '$lib/components';
	import { latinDigits } from '$lib/components/digits';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { DAFTAR } from '$lib/messages/daftar';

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
		(tables ?? []).filter((t) => !needle || t.name.toLowerCase().includes(needle) || (t.label ?? '').toLowerCase().includes(needle))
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
					<li data-table={t.name}>
						<a href="{base}/daftar/t/{encodeURIComponent(t.name)}">{t.label ?? t.name}</a>
						<span class="meta">
							<code dir="ltr">{t.name}</code>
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
		font-size: var(--kit-font-size-lg);
	}
	.hint {
		margin: 0.25rem 0 0.75rem;
		color: var(--kit-color-text-muted);
		font-size: var(--kit-font-size-sm);
	}
	.tables {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		gap: var(--space-gap-inline);
	}
	li {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding-block-end: 0.75rem;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	a {
		display: flex;
		align-items: center;
		min-block-size: var(--kit-size-touch);
		padding: 0.25rem var(--space-inset-card) 0;
		font-weight: 700;
		color: var(--color-text-brand);
	}
	a:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.meta,
	.badges {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		padding-inline: var(--space-inset-card);
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
	}
</style>
