<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { me } from '$lib/api/auth';
	import { catalogue, exportCsv, PERM_EXPORT, PERM_REVEAL, type Filter, type Table } from '$lib/api/daftar';
	import { modules } from '$lib/api/modules';
	import { Button, ErrorPanel, Link, Ltr, PageHeader, Skeleton, toasts } from '$lib/components';
	import { ListDetail, type ListState } from '$lib/components/patterns';
	import { allowed } from '$lib/menu';
	import { problemMessage } from '$lib/messages';
	import { DAFTAR, TABLES } from '$lib/messages/daftar';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import type { EntityInfo } from '$lib/types';
	import type { RecordsSource } from '$lib/view/reads';
	import { commandRunner, describeRecord, download, historyLoader, linkTo, revealer, rowLoader, tableLoader, valueLoader } from '../../describe';

	/** One table through the list → detail pattern; edits through the entity's commands where `editable`. */
	const name = $derived(page.params.table ?? '');

	let table = $state<Table | null>(null);
	let info = $state<EntityInfo | undefined>(undefined);
	let perms = $state<string[]>([]);
	let failure = $state('');
	let attempt = $state(0);

	// what the list currently shows, for export
	let q = $state('');
	let filters = $state<Filter[]>([]);
	let visible = $state<string[]>([]);
	let openKey = $state<string | undefined>(undefined);
	let exporting = $state(false);

	$effect(() => {
		void attempt;
		const n = name;
		const by = page.url.searchParams.get('by');
		const v = page.url.searchParams.get('v');
		failure = '';
		table = null;
		// Left for another table: a slow answer for this one must not stand in its place.
		let live = true;
		Promise.all([catalogue(), me()])
			.then(async ([c, u]) => {
				if (!live) return;
				const t = c.tables.find((x) => x.name === n);
				if (!t) {
					failure = DAFTAR.tableNotFound;
					return;
				}
				perms = u.perms;
				info = undefined;
				if (t.entity_type) {
					const mods = await modules();
					if (!live) return;
					info = mods.filter((m) => m.enabled).flatMap((m) => m.entities).find((e) => e.type === t.entity_type);
				}
				// a foreign-key link: open the row by key, or filter on the referenced column
				openKey = undefined;
				filters = [];
				if (by && v !== null) {
					const col = t.columns.find((x) => x.name === by);
					const keyed = col?.primary_key && t.columns.filter((x) => x.primary_key).length === 1 && col.mask === 'visible';
					if (keyed) openKey = v;
					else if (col) filters = [{ column: by, op: 'eq', value: col.kind === 'integer' || col.kind === 'real' ? Number(v) : v }];
				}
				q = '';
				visible = t.columns.filter((x) => x.mask !== 'hidden').map((x) => x.name);
				table = t;
			})
			.catch((e) => {
				if (live) failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			});
		return () => (live = false);
	});

	const entity = $derived(table ? describeRecord(info, table) : null);
	const canEdit = $derived(!!table?.editable && !!table.entity_type && !!info);

	/**
	 * The list from its screen document (UI primitives stage 6b-2), behind a
	 * switch that is off: the document's one `list-detail` node draws the
	 * toolbar, the table and the sheet through `ViewTree`. The route keeps the
	 * header, the table facts, what it loads first and the permissions.
	 */
	const tree = useTree('daftar-table');
	/** What the markup below passes to ListDetail, as the read's answer: a loader is present or absent by the same permissions. */
	const source = $derived<RecordsSource | null>(
		table && entity
			? {
					entity,
					load: tableLoader(table.name),
					loadRow: rowLoader(table.name),
					loadHistory: historyLoader(table.name),
					reveal: allowed(perms, PERM_REVEAL) ? revealer(table.name) : undefined,
					link: linkTo,
					loadValue: canEdit ? valueLoader(table.entity_type!) : undefined,
					run: canEdit ? commandRunner : undefined,
					filters: $state.snapshot(filters) // a plain copy: the list never writes into the route's state
				}
			: null
	);

	const exportNow = () => exportShown({ q, filters, visible });

	/** Exports what the list shows: its visible columns, its filters and its applied search. */
	async function exportShown(s: ListState) {
		if (!table) return;
		exporting = true;
		try {
			const blob = await exportCsv({ table: table.name, columns: s.visible, filters: s.filters, q: s.q || undefined });
			download(blob, `${table.name}.csv`);
			toasts.show(DAFTAR.exported, 'success');
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger', 0);
		} finally {
			exporting = false;
		}
	}
</script>

{#snippet exportAction(s: ListState)}
	{#if allowed(perms, PERM_EXPORT)}
		<Button loading={exporting} title={DAFTAR.exportHint} onclick={() => exportShown(s)}>{DAFTAR.export}</Button>
	{/if}
{/snippet}

{#snippet hand()}
	<ListDetail
		entity={entity!}
		load={tableLoader(table!.name)}
		loadRow={rowLoader(table!.name)}
		loadHistory={historyLoader(table!.name)}
		reveal={allowed(perms, PERM_REVEAL) ? revealer(table!.name) : undefined}
		link={linkTo}
		loadValue={canEdit ? valueLoader(table!.entity_type!) : undefined}
		run={canEdit ? commandRunner : undefined}
		bind:q
		bind:filters
		bind:visible
		{openKey}
		idPrefix="daftar-"
	>
		{#snippet actions()}
			{#if allowed(perms, PERM_EXPORT)}
				<Button loading={exporting} title={DAFTAR.exportHint} onclick={exportNow}>{DAFTAR.export}</Button>
			{/if}
		{/snippet}
	</ListDetail>
{/snippet}

{#if failure}
	<PageHeader title={DAFTAR.title} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
	<p><Link href="{base}/daftar">{DAFTAR.back}</Link></p>
{:else if !table || !entity}
	<Skeleton lines={6} />
{:else}
	<PageHeader title={entity.labelPlural} description={TABLES[table.name]?.text ?? DAFTAR.classHints[table.class]}>
		{#snippet actions()}
			<Link href="{base}/daftar">{DAFTAR.back}</Link>
			{#if table?.owner_screen}<Link href="{base}{table.owner_screen}">{DAFTAR.ownerScreen}</Link>{/if}
		{/snippet}
	</PageHeader>
	<p class="meta">
		<span>{DAFTAR.rows(table.rows)}</span>
		<span aria-hidden="true">·</span>
		<span>{DAFTAR.classes[table.class]}</span>
		<span aria-hidden="true">·</span>
		<span class="mode" class:edit={canEdit}>{canEdit ? DAFTAR.editable : DAFTAR.readOnly}</span>
		<span class="tech">{DAFTAR.technicalName}: <Ltr code text={table.name} /></span>
	</p>
	{#key table.name}
		{#if tree && source}
			{#await loadTree()}
				<Skeleton lines={6} />
			{:then { SCREENS, draws, fill, ViewTree, givenReads }}
				{#if draws(SCREENS['daftar-table'])}
					<!-- The loaded table's name, not the address's: on the way to another table the old one
						is still drawn for a moment, and a new name would make it read its rows once more. -->
					<ViewTree root={fill(SCREENS['daftar-table'], { table: table?.name ?? name, open: openKey })} reads={givenReads({ records: { ...source!, actions: exportAction } })} />
				{:else}
					{@render hand()}
				{/if}
			{:catch}
				{@render hand()}
			{/await}
		{:else}
			{@render hand()}
		{/if}
	{/key}
{/if}

<style>
	.meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.mode {
		padding: 0 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
	}
	.mode.edit {
		color: var(--color-text-default);
		border-color: var(--color-state-success);
	}
	.tech {
		margin-inline-start: auto;
	}
</style>
