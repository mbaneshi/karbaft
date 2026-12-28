<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import type { Filter, HistoryEntry, Row } from '$lib/api/daftar';
	import { NETWORK_ERROR, Problem } from '$lib/api/core';
	import { problemMessage } from '$lib/messages';
	import { PATTERNS } from '$lib/messages/patterns';
	import Button from '../Button.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Link from '../Link.svelte';
	import Sheet from '../Sheet.svelte';
	import Skeleton from '../Skeleton.svelte';
	import TextField from '../TextField.svelte';
	import { toasts } from '../toast.svelte';
	import DataTable from '../data/DataTable.svelte';
	import HistoryDiff from '../data/HistoryDiff.svelte';
	import RevealCell from '../data/RevealCell.svelte';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import { cellText } from '../data/format';
	import { faDigits } from '../digits';
	import ColumnChoices from '../data/ColumnChoices.svelte';
	import KindValue from '../data/KindValue.svelte';
	import RecordCards from '../data/RecordCards.svelte';
	import { pictureOf } from '../data/kinds';
	import { kindColumns } from '../data/references.svelte';
	import type { TableColumn, TableQuery } from '../data/table';
	import EntityForm from './EntityForm.svelte';
	import type {
		CommandRunner,
		EntityDescription,
		HistoryLoader,
		Linker,
		ListLoader,
		ListState,
		PatternColumn,
		Revealer,
		RowLoader,
		ValueLoader
	} from './types';

	/**
	 * The list → detail pattern (FD-27). A searchable, filterable, keyset-paged
	 * `DataTable` of one entity; Enter on a row (or a click) opens its detail
	 * in a sheet: every field, foreign keys as links, masked fields with a
	 * reveal button when the screen allows it, and the row's history. Edit and
	 * create open the `EntityForm` pattern in the same sheet. Everything
	 * specific comes from `entity` and the loaders; the screen decides
	 * permissions by passing (or not passing) `reveal`, `loadValue` and `run`.
	 * The `actions` snippet is handed what the list shows (the applied search,
	 * the filters, the visible columns), so a toolbar button such as export
	 * needs no binding to them.
	 */
	let {
		entity,
		load,
		loadRow,
		loadHistory,
		reveal,
		link,
		loadValue,
		run,
		pageSize = 25,
		searchable = true,
		q = $bindable(''),
		filters = $bindable([]),
		visible = $bindable(untrack(() => entity.columns.filter((c) => c.mask !== 'hidden').map((c) => c.key))),
		openKey,
		idPrefix = 'ld-',
		actions,
		layout,
		count = false,
		zeroWords
	}: {
		entity: EntityDescription;
		load: ListLoader;
		/** The detail's row; without it the list row is shown as is. */
		loadRow?: RowLoader;
		loadHistory?: HistoryLoader;
		/** Present when the person may reveal masked values (the server checks and audits). */
		reveal?: Revealer;
		link?: Linker;
		/** Present when the person may edit: loads the full data for the form. */
		loadValue?: ValueLoader;
		run?: CommandRunner;
		pageSize?: number;
		searchable?: boolean;
		/** The applied search text. */
		q?: string;
		filters?: Filter[];
		visible?: string[];
		/** A row to open on arrival (a foreign-key link). */
		openKey?: string;
		idPrefix?: string;
		/** Extra toolbar buttons (export, …); receives what the list shows. */
		actions?: Snippet<[ListState]>;
		/**
		 * The same list as a table or as cards, its columns drawn by their kinds
		 * (data/kinds.ts). Absent: the plain table, as before.
		 */
		layout?: 'table' | 'cards';
		/** Say how many records there are, and how many of them show; needs a loader that counts. */
		count?: boolean;
		/** For a money column, the wording key said instead of zero: this screen's rule, not the column's. */
		zeroWords?: Record<string, string>;
	} = $props();

	let numbers = $state<{ count: number; total: number; narrowed: boolean }>();

	const drawn = kindColumns(
		() => entity,
		() => !!layout,
		() => zeroWords
	);

	/** Cards only where most records have a picture; a list without pictures is plain rows. */
	let pictured = $state(true);
	function mostPictured(rows: Row[]): boolean {
		const col = drawn.columns.find((c) => c.show?.as === 'image');
		if (col?.show?.as !== 'image') return false;
		const show = col.show;
		const has = (r: Row) => {
			const cell = r.cells[col.key];
			return cell?.state === 'value' && !!pictureOf(cell.value, show, 96);
		};
		return rows.filter(has).length * 2 > rows.length;
	}
	const tableColumns = $derived(layout === 'cards' && !pictured ? drawn.columns.filter((c) => c.show?.as !== 'image') : drawn.columns);
	const blank = (v: unknown) => v === null || v === '' || (Array.isArray(v) && v.length === 0);

	const canEdit = $derived(!!loadValue && !!entity.commands.update);
	const canCreate = $derived(!!entity.commands.create && !!run);

	// ---- search (applied after a short pause) and list refresh ----
	let typed = $state(untrack(() => q));
	let generation = $state(0);
	let timer: ReturnType<typeof setTimeout> | undefined;
	function onsearch() {
		clearTimeout(timer);
		timer = setTimeout(() => (q = typed.trim()), 300);
	}
	function applyNow(e: SubmitEvent) {
		e.preventDefault();
		clearTimeout(timer);
		q = typed.trim();
	}

	// The rows on screen, so a click on a cell can open its row.
	let shownRows: Row[] = [];
	let lseq = 0;
	const tableLoad = $derived.by(() => {
		const search = q;
		return async (tq: TableQuery) => {
			const mine = ++lseq;
			const page = await load(count ? { ...tq, count } : tq, search);
			if (mine === lseq) {
				shownRows = page.rows;
				// Decided by the whole list, so that narrowing does not change its shape.
				if (!search && !tq.filters.length && !tq.after && page.rows.length) pictured = mostPictured(page.rows);
				numbers =
					page.count === undefined ? undefined : { count: page.count, total: page.total ?? page.count, narrowed: !!search || tq.filters.length > 0 };
			}
			return page;
		};
	});

	function onclick(e: MouseEvent) {
		const t = e.target as HTMLElement;
		if (t.closest('button, a, input, select, textarea, label')) return;
		const cell = t.closest<HTMLElement>('td[data-r]');
		const r = cell ? Number(cell.dataset.r) : 0;
		if (r > 0 && shownRows[r - 1]) openRow(shownRows[r - 1]);
	}

	// ---- the detail sheet ----
	type Mode = 'view' | 'edit' | 'create';
	let sheetOpen = $state(false);
	let mode = $state<Mode>('view');
	let row = $state<Row | null>(null);
	let rowStatus = $state<'loading' | 'ready' | 'error'>('ready');
	let rowError = $state('');
	let history = $state<HistoryEntry[] | null>(null);
	let historyError = $state('');
	let form = $state<{ id?: string; version?: number; value: Record<string, unknown> } | null>(null);
	let formError = $state('');
	let notice = $state('');
	let formKey = $state(0);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	function titleOf(r: Row | null): string {
		if (!r) return entity.label;
		const col = entity.columns.find((c) => c.key === entity.titleColumn);
		const cell = col ? r.cells[col.key] : undefined;
		return cell?.state === 'value' && cell.value !== null && cell.value !== '' ? cellText(cell, col!.kind) : r.key;
	}
	const sheetTitle = $derived(
		mode === 'create' ? PATTERNS.newTitle(entity.label) : mode === 'edit' ? PATTERNS.editTitle(titleOf(row)) : `${entity.label} ${titleOf(row)}`
	);

	async function fetchRow(key: string, fallback: Row | null) {
		rowError = '';
		if (!loadRow) {
			row = fallback;
			rowStatus = 'ready';
		} else {
			rowStatus = 'loading';
			try {
				row = await loadRow(key);
				rowStatus = 'ready';
			} catch (e) {
				rowError = message(e);
				rowStatus = 'error';
			}
		}
		history = null;
		historyError = '';
		if (loadHistory) {
			try {
				history = await loadHistory(key);
			} catch (e) {
				historyError = message(e);
			}
		}
	}

	function openRow(r: Row) {
		mode = 'view';
		notice = '';
		row = r;
		sheetOpen = true;
		void fetchRow(r.key, r);
	}
	function openKeyed(key: string) {
		mode = 'view';
		notice = '';
		row = null;
		sheetOpen = true;
		void fetchRow(key, null);
	}
	$effect(() => {
		if (openKey) untrack(() => openKeyed(openKey));
	});

	async function startEdit() {
		if (!row || !loadValue) return;
		formError = '';
		try {
			form = await loadValue(row);
			formKey++;
			mode = 'edit';
		} catch (e) {
			formError = message(e);
		}
	}
	function startCreate() {
		form = { value: {} };
		formKey++;
		row = null;
		notice = '';
		mode = 'create';
		sheetOpen = true;
	}
	async function saved(r: { id: string; version: number }) {
		const created = mode === 'create';
		notice = created ? PATTERNS.created : PATTERNS.saved;
		toasts.show(notice, 'success');
		mode = 'view';
		generation++;
		await fetchRow(r.id, row && !created ? { ...row, version: r.version } : row);
	}
	function deleted() {
		sheetOpen = false;
		toasts.show(PATTERNS.deleted, 'success');
		generation++;
	}

	const columnMap = $derived(Object.fromEntries(entity.columns.map((c) => [c.key, { label: c.label, kind: c.kind }])));
</script>

{#snippet revealSlot({ row: r, column }: { row: Row; column: TableColumn })}
	<RevealCell label={column.label} kind={column.kind} reveal={() => reveal!(r, column as PatternColumn)} />
{/snippet}

<div class="list-detail">
	<div class="bar">
		{#if searchable}
			<form class="search" role="search" aria-label={PATTERNS.searchIn(entity.labelPlural)} onsubmit={applyNow}>
				<TextField id="{idPrefix}search" type="search" label={PATTERNS.search} bind:value={typed} oninput={onsearch} />
			</form>
		{/if}
		<div class="bar-actions">
			{@render actions?.({ q, filters, visible })}
			{#if canCreate}
				<Button variant="primary" icon="plus" onclick={startCreate}>{PATTERNS.create(entity.label)}</Button>
			{/if}
		</div>
	</div>

	<ColumnChoices {idPrefix} columns={drawn.columns} bind:filters />

	{#if numbers}
		<p class="numbers" aria-live="polite">
			{numbers.narrowed
				? KIT_DATA.countOf(faDigits(String(numbers.count)), faDigits(String(numbers.total)), entity.label)
				: KIT_DATA.countOnly(faDigits(String(numbers.count)), entity.label)}
		</p>
	{/if}

	{#snippet cardRows({ rows, columns }: { rows: Row[]; columns: TableColumn[] })}
		<RecordCards label={entity.labelPlural} {rows} {columns} titleColumn={entity.titleColumn} onrowopen={openRow} />
	{/snippet}

	<!-- Enter on a cell opens the row (keyboard); a click on a cell does the same here. -->
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
	<div class="table" {onclick}>
		{#key `${q}|${generation}`}
			<DataTable
				label={entity.labelPlural}
				columns={tableColumns}
				load={tableLoad}
				{pageSize}
				bind:visible
				bind:filters
				reveal={reveal ? revealSlot : undefined}
				onrowopen={openRow}
				drawRows={layout === 'cards' && pictured ? cardRows : undefined}
			/>
		{/key}
	</div>
</div>

<Sheet bind:open={sheetOpen} title={sheetTitle}>
	{#if mode === 'view'}
		{#if notice}<p class="notice" role="status">{notice}</p>{/if}
		{#if rowStatus === 'error'}
			<ErrorPanel title={PATTERNS.rowFailed} message={rowError} />
		{:else if !row}
			<Skeleton lines={4} />
			<p class="kit-visually-hidden" role="status">{PATTERNS.loadingRow}</p>
		{:else}
			{#if canEdit}
				<div class="detail-actions">
					<Button variant="primary" onclick={startEdit}>{PATTERNS.edit}</Button>
				</div>
				{#if formError}<p class="error" role="alert">{formError}</p>{/if}
			{/if}
			<section aria-labelledby="{idPrefix}details">
				<h3 id="{idPrefix}details">{PATTERNS.details}</h3>
				<dl class="fields">
					{#each drawn.columns as c (c.key)}
						{@const cell = row.cells[c.key]}
						{#if cell && !(layout && cell.state === 'value' && blank(cell.value))}
							<div class="field" data-field={c.key}>
								<dt>{c.label}</dt>
								<dd>
									{#if cell.state === 'masked'}
										{#if reveal}
											{#key row.key}<RevealCell label={c.label} kind={c.kind} reveal={() => reveal(row!, c)} />{/key}
										{:else}
											<span class="muted">{PATTERNS.masked}</span>
										{/if}
									{:else if cell.state === 'hidden'}
										<span class="muted">{PATTERNS.hidden}</span>
									{:else if c.foreignKey && link && cell.value !== null && link(c.foreignKey, cell.value)}
										<Link href={link(c.foreignKey, cell.value)!} aria-label={PATTERNS.related(c.foreignKey.table)}
											><bdi>{cellText(cell, c.kind)}</bdi></Link
										>
									{:else if c.show}
										<KindValue value={cell.value} show={c.show} />
									{:else}
										<bdi>{cellText(cell, c.kind)}</bdi>
									{/if}
								</dd>
							</div>
						{/if}
					{/each}
				</dl>
			</section>
			{#if loadHistory}
				<section aria-labelledby="{idPrefix}history">
					<h3 id="{idPrefix}history">{PATTERNS.history}</h3>
					{#if historyError}
						<ErrorPanel title={PATTERNS.historyFailed} message={historyError} />
					{:else if history === null}
						<Skeleton lines={2} />
					{:else}
						<HistoryDiff items={history} columns={columnMap} title={PATTERNS.history} />
					{/if}
				</section>
			{/if}
		{/if}
	{:else if form && run}
		{#key formKey}
			<EntityForm
				{entity}
				id={mode === 'edit' ? form.id : undefined}
				version={form.version}
				value={form.value}
				title={titleOf(row)}
				{run}
				idPrefix="{idPrefix}form-"
				autofocus
				onsaved={saved}
				ondeleted={deleted}
				oncancel={() => (mode === 'create' ? (sheetOpen = false) : (mode = 'view'))}
				onreload={startEdit}
			/>
		{/key}
	{/if}
</Sheet>

<style>
	.numbers {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.list-detail {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
	.search {
		flex: 1 1 14rem;
		max-inline-size: 24rem;
	}
	.search :global(.kit-field) {
		margin-block-end: 0;
	}
	.bar-actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
	.table {
		min-inline-size: 0;
	}
	.table :global(td[data-r]) {
		cursor: pointer;
	}
	h3 {
		margin: var(--space-gap-stack) 0 0.5rem;
		font-size: var(--font-size-md);
	}
	.fields {
		display: grid;
		grid-template-columns: minmax(7rem, auto) 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
	}
	.field {
		display: contents;
	}
	dt {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
		align-self: center;
	}
	dd {
		margin: 0;
		min-block-size: var(--size-touch);
		display: flex;
		align-items: center;
		overflow-wrap: anywhere;
		min-inline-size: 0;
	}
	.muted {
		color: var(--color-text-muted);
	}
	.detail-actions {
		display: flex;
		gap: var(--space-gap-inline);
	}
	.notice {
		margin: 0 0 0.5rem;
		color: var(--color-state-success);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
