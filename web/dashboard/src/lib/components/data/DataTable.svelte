<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import type { Filter, FilterOp, Row } from '$lib/api/daftar';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import Button from '../Button.svelte';
	import DatePicker from '../DatePicker.svelte';
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import NumberField from '../NumberField.svelte';
	import Link from '../Link.svelte';
	import Select from '../Select.svelte';
	import Skeleton from '../Skeleton.svelte';
	import TextField from '../TextField.svelte';
	import { faDigits } from '../digits';
	import { cellText } from './format';
	import { choicesOf } from './kinds';
	import KindValue from './KindValue.svelte';
	import {
		filterText,
		needsValue,
		opsFor,
		parseFilterValue,
		type Loader,
		type TableColumn,
		type TableQuery
	} from './table';

	/**
	 * The kit's data table (spec 2026-12-08 Part 2; Daftar's browse contract).
	 *
	 * - Keyset paging: the loader gets the previous page's opaque `next` as
	 *   `after` and never builds a cursor itself; going back replays the
	 *   cursors already seen. Sort, filters or columns changing start again
	 *   at page one.
	 * - Masked and hidden cells never render a value: they show their state,
	 *   and a masked cell renders the `reveal` slot (the screen decides who
	 *   may reveal and calls the API).
	 * - ARIA grid with one tab stop: arrow keys move between cells (left and
	 *   right follow the reading direction), Home/End within a row,
	 *   Ctrl+Home/End to the corners, Enter opens a row (`onrowopen`).
	 * - In a narrow container (phones) every row becomes a card.
	 */
	let {
		label,
		columns,
		load,
		pageSize = 50,
		visible = $bindable(columns.filter((c) => c.mask !== 'hidden').map((c) => c.key)),
		sort = $bindable(undefined),
		desc = $bindable(false),
		filters = $bindable([]),
		selectable = false,
		selected = $bindable([]),
		reveal,
		empty,
		noMatch,
		tools = true,
		editing = $bindable(false),
		picking = $bindable(false),
		reload = 0,
		rowAction,
		rowActionLabel = '',
		rowHref,
		onrowopen,
		drawRows
	}: {
		/** Accessible name of the grid. */
		label: string;
		columns: TableColumn[];
		load: Loader;
		pageSize?: number;
		/** Keys of the visible columns, in column order. */
		visible?: string[];
		sort?: string;
		desc?: boolean;
		filters?: Filter[];
		selectable?: boolean;
		/** Keys of the selected rows (kept across pages). */
		selected?: string[];
		/** Rendered in a masked cell; receives the row and the column. */
		reveal?: Snippet<[{ row: Row; column: TableColumn }]>;
		/** Shown instead of the default empty state when there are no rows and no filters. */
		empty?: Snippet;
		/** Shown when a search or the filters leave nothing. */
		noMatch?: Snippet;
		/**
		 * The filter and column controls; off when the loader cannot filter (e.g. the entity list API).
		 * `panels`: the screen draws the two buttons and binds `editing` and `picking`.
		 */
		tools?: boolean | 'panels';
		/** The filter editor is open. */
		editing?: boolean;
		/** The column picker is open. */
		picking?: boolean;
		/** Raise it to fetch the current page again, keeping page and sort. */
		reload?: number;
		/** Where a row leads: its first unmasked cell becomes a link to it (open in a new tab, copy the address). */
		rowHref?: (row: Row) => string;
		onrowopen?: (row: Row) => void;
		/** A trailing cell per row (e.g. an edit button); receives the row and its name (first column). */
		rowAction?: Snippet<[{ row: Row; name: string }]>;
		/** The action column's header, read by screen readers only. */
		rowActionLabel?: string;
		/** Draws the rows in place of the table (cards); every state stays the table's. */
		drawRows?: Snippet<[{ rows: Row[]; columns: TableColumn[] }]>;
	} = $props();

	const uid = $props.id();

	// ---- loading and keyset paging ----
	let rows = $state<Row[]>([]);
	let next = $state<string | null>(null);
	let status = $state<'loading' | 'ready' | 'error'>('loading');
	let failure = $state('');
	let seq = 0;

	const shown = $derived(columns.filter((c) => visible.includes(c.key)));
	const linked = $derived(shown.find((c) => (c.mask ?? 'visible') === 'visible')?.key);
	const queryKey = $derived(JSON.stringify([sort, desc, filters, visible]));

	/**
	 * Keyset paging state, tied to the query it belongs to: `afters[p]` is the
	 * cursor that loads page p (page 0 has none). A different query (sort,
	 * filters, columns) starts again at page one without any effect writing state.
	 */
	let paging = $state<{ key: string; afters: (string | undefined)[]; page: number }>({ key: '', afters: [undefined], page: 0 });
	const current = $derived(paging.key === queryKey ? paging : { key: queryKey, afters: [undefined], page: 0 });
	const page = $derived(current.page);

	$effect(() => {
		void reload;
		const q: TableQuery = {
			after: current.afters[current.page],
			limit: pageSize,
			sort,
			desc: sort ? desc : undefined,
			filters: $state.snapshot(filters) as Filter[],
			columns: [...visible]
		};
		void fetchPage(q);
	});

	async function fetchPage(q: TableQuery) {
		const mine = ++seq;
		status = 'loading';
		try {
			const res = await load(q);
			if (mine !== seq) return;
			rows = res.rows;
			next = res.next;
			status = 'ready';
		} catch (e) {
			if (mine !== seq) return;
			failure = e instanceof Error && e.message ? e.message : KIT_DATA.loadFailed;
			status = 'error';
		}
	}

	function retry() {
		paging = { ...current };
	}
	function goNext() {
		if (!next) return;
		paging = { key: queryKey, afters: [...current.afters.slice(0, current.page + 1), next], page: current.page + 1 };
	}
	function goPrev() {
		if (current.page > 0) paging = { ...current, page: current.page - 1 };
	}

	// ---- sort ----
	function toggleSort(c: TableColumn) {
		if (!c.sortable) return;
		if (sort !== c.key) {
			sort = c.key;
			desc = false;
		} else if (!desc) desc = true;
		else {
			sort = undefined;
			desc = false;
		}
	}
	const ariaSort = (c: TableColumn) =>
		sort === c.key ? (desc ? 'descending' : 'ascending') : c.sortable ? 'none' : undefined;

	// ---- selection ----
	const pageKeys = $derived(rows.map((r) => r.key));
	const allOnPage = $derived(pageKeys.length > 0 && pageKeys.every((k) => selected.includes(k)));
	const someOnPage = $derived(pageKeys.some((k) => selected.includes(k)));
	function toggleRow(key: string) {
		selected = selected.includes(key) ? selected.filter((k) => k !== key) : [...selected, key];
	}
	function togglePage() {
		selected = allOnPage
			? selected.filter((k) => !pageKeys.includes(k))
			: [...selected, ...pageKeys.filter((k) => !selected.includes(k))];
	}
	function rowName(r: Row): string {
		const first = shown[0];
		const c = first ? r.cells[first.key] : undefined;
		return c?.state === 'value' && c.value !== null ? cellText(c, first.kind) : r.key;
	}

	// ---- filters ----
	let fColumn = $state('');
	let fOp = $state('');
	let fText = $state('');
	let fNumber = $state<number | null>(null);
	let fDay = $state<string | null>(null);
	let fBool = $state('true');
	let fError = $state('');
	const filterable = $derived(columns.filter((c) => opsFor(c).length > 0));
	const fCol = $derived(columns.find((c) => c.key === fColumn));
	const fOps = $derived(fCol ? opsFor(fCol) : []);
	function pickColumn(key: string) {
		const c = columns.find((x) => x.key === key);
		fOp = c ? opsFor(c)[0] : '';
		fError = '';
	}

	function openEditor() {
		editing = true;
		fColumn = (filterable.find((c) => (c.mask ?? 'visible') === 'visible') ?? filterable[0])?.key ?? '';
		pickColumn(fColumn);
		fText = '';
		fNumber = null;
		fDay = null;
		fError = '';
	}
	// A screen may open the editor itself: it starts with a column, and starts anew each time.
	$effect(() => {
		if (!editing) fColumn = '';
		else if (!fColumn) untrack(openEditor);
	});
	function addFilter() {
		if (!fCol) return;
		const op = fOp as FilterOp;
		let value: unknown;
		if (needsValue(op)) {
			const raw = choicesOf(fCol)
				? fText
				: fCol.kind === 'integer' || fCol.kind === 'real'
					? fNumber
					: fCol.kind === 'datetime'
						? fDay
						: fCol.kind === 'boolean'
							? fBool
							: fText.trim();
			value = parseFilterValue(fCol.kind, raw);
			if (value === undefined) {
				fError = KIT_DATA.filterValueMissing;
				return;
			}
		}
		filters = [...filters, needsValue(op) ? { column: fCol.key, op, value } : { column: fCol.key, op }];
		editing = false;
	}
	function removeFilter(i: number) {
		filters = filters.filter((_, j) => j !== i);
	}

	// ---- column picker ----
	function setVisible(key: string, on: boolean) {
		const want = on ? [...visible, key] : visible.filter((k) => k !== key);
		if (want.length === 0) return; // keep at least one column
		visible = columns.map((c) => c.key).filter((k) => want.includes(k));
	}

	// ---- keyboard grid (roving tab stop) ----
	let grid = $state<HTMLTableElement>();
	let ar = $state(0); // 0 = header row
	let ac = $state(0);
	const colCount = $derived(shown.length + (selectable ? 1 : 0) + (rowAction ? 1 : 0));
	const rowCount = $derived(rows.length + 1);

	function cellAt(r: number, c: number): HTMLElement | null {
		return grid?.querySelector<HTMLElement>(`[data-r="${r}"][data-c="${c}"]`) ?? null;
	}
	function targetOf(cell: HTMLElement): HTMLElement {
		return cell.querySelector<HTMLElement>('button, input, a[href], select, textarea') ?? cell;
	}

	$effect(() => {
		// clamp after the page or columns change, then hand out the single tab stop
		void rows;
		void shown;
		if (ar >= rowCount) ar = rowCount - 1;
		if (ac >= colCount) ac = Math.max(0, colCount - 1);
		if (!grid) return;
		for (const el of grid.querySelectorAll<HTMLElement>('[data-r]')) {
			el.tabIndex = -1;
			for (const t of el.querySelectorAll<HTMLElement>('button, input, a[href], select, textarea')) t.tabIndex = -1;
		}
		const cell = cellAt(ar, ac) ?? cellAt(0, 0);
		if (cell) targetOf(cell).tabIndex = 0;
	});

	function move(r: number, c: number) {
		ar = Math.max(0, Math.min(rowCount - 1, r));
		ac = Math.max(0, Math.min(colCount - 1, c));
		const cell = cellAt(ar, ac);
		if (!cell) return;
		const t = targetOf(cell);
		for (const el of grid!.querySelectorAll<HTMLElement>('[tabindex="0"]')) el.tabIndex = -1;
		t.tabIndex = 0;
		t.focus();
	}

	function onkey(e: KeyboardEvent) {
		const rtl = getComputedStyle(e.currentTarget as Element).direction !== 'ltr';
		const fwd = rtl ? 'ArrowLeft' : 'ArrowRight';
		const back = rtl ? 'ArrowRight' : 'ArrowLeft';
		const ctrl = e.ctrlKey || e.metaKey;
		switch (e.key) {
			case 'ArrowDown':
				move(ar + 1, ac);
				break;
			case 'ArrowUp':
				move(ar - 1, ac);
				break;
			case fwd:
				move(ar, ac + 1);
				break;
			case back:
				move(ar, ac - 1);
				break;
			case 'Home':
				move(ctrl ? 0 : ar, 0);
				break;
			case 'End':
				move(ctrl ? rowCount - 1 : ar, colCount - 1);
				break;
			case 'Enter': {
				const t = e.target as HTMLElement;
				if (ar > 0 && onrowopen && t.matches('[data-r]')) onrowopen(rows[ar - 1]);
				return;
			}
			default:
				return;
		}
		e.preventDefault();
	}

	function onfocusin(e: FocusEvent) {
		const cell = (e.target as HTMLElement).closest<HTMLElement>('[data-r]');
		if (!cell) return;
		ar = Number(cell.dataset.r);
		ac = Number(cell.dataset.c);
	}

	const busy = $derived(status === 'loading');
	const firstData = $derived(selectable ? 1 : 0);
</script>

<div class="dt">
	{#if tools === true || (tools && filters.length)}
	<div class="toolbar">
		<ul class="chips" aria-label={KIT_DATA.filters}>
			{#each filters as f, i (i)}
				{@const text = filterText(f, columns.find((c) => c.key === f.column))}
				<li class="chip">
					<span>{text}</span>
					<button type="button" class="chip-x" aria-label={KIT_DATA.removeFilter(text)} onclick={() => removeFilter(i)}>
						<svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
					</button>
				</li>
			{/each}
		</ul>
		<div class="actions">
			<!-- The words for «nothing matches» carry this button themselves. -->
			{#if filters.length && !(noMatch && status === 'ready' && rows.length === 0)}
				<Button variant="quiet" onclick={() => (filters = [])}>{KIT_DATA.clearFilters}</Button>
			{/if}
			{#if tools === true}
			<Button icon="plus" aria-expanded={editing} aria-controls="{uid}-filter" onclick={() => (editing ? (editing = false) : openEditor())}
				>{KIT_DATA.addFilter}</Button
			>
			<Button icon="table" aria-expanded={picking} aria-controls="{uid}-cols" onclick={() => (picking = !picking)}>{KIT_DATA.columns}</Button>
			{/if}
		</div>
	</div>
	{/if}

	{#if editing}
		<form
			id="{uid}-filter"
			class="panel filter"
			aria-label={KIT_DATA.addFilter}
			onsubmit={(e) => {
				e.preventDefault();
				addFilter();
			}}
		>
			<Select id="{uid}-fcol" label={KIT_DATA.filterColumn} options={filterable.map((c) => ({ value: c.key, label: c.label }))}
				bind:value={fColumn}
				onchange={pickColumn}
			/>
			<Select id="{uid}-fop" label={KIT_DATA.filterOp} options={fOps.map((o) => ({ value: o, label: KIT_DATA.ops[o] }))} bind:value={fOp} />
			{#if fCol && needsValue(fOp as FilterOp)}
				{#if choicesOf(fCol)}
					<Select id="{uid}-fval" label={KIT_DATA.filterValue} options={choicesOf(fCol)!} bind:value={fText} error={fError || undefined} />
				{:else if fCol.kind === 'integer' || fCol.kind === 'real'}
					<NumberField id="{uid}-fval" label={KIT_DATA.filterValue} bind:value={fNumber} error={fError || undefined} />
				{:else if fCol.kind === 'datetime'}
					<DatePicker id="{uid}-fval" label={KIT_DATA.filterValue} bind:value={fDay} error={fError || undefined} />
				{:else if fCol.kind === 'boolean'}
					<Select
						id="{uid}-fval"
						label={KIT_DATA.filterValue}
						options={[
							{ value: 'true', label: KIT_DATA.yes },
							{ value: 'false', label: KIT_DATA.no }
						]}
						bind:value={fBool}
					/>
				{:else}
					<TextField id="{uid}-fval" label={KIT_DATA.filterValue} bind:value={fText} error={fError || undefined} />
				{/if}
			{/if}
			<div class="panel-actions">
				<Button type="submit" variant="primary">{KIT_DATA.applyFilter}</Button>
				<Button variant="quiet" onclick={() => (editing = false)}>{KIT_DATA.cancel}</Button>
			</div>
		</form>
	{/if}

	{#if picking}
		<fieldset id="{uid}-cols" class="panel cols">
			<legend>{KIT_DATA.columnsHint}</legend>
			{#each columns as c (c.key)}
				<label class="pick">
					<input
						type="checkbox"
						checked={visible.includes(c.key)}
						disabled={visible.length === 1 && visible.includes(c.key)}
						onchange={(e) => setVisible(c.key, e.currentTarget.checked)}
					/>
					<span>{c.label}</span>
				</label>
			{/each}
		</fieldset>
	{/if}

	{#if selectable && selected.length}
		<p class="selection" aria-live="polite">{KIT_DATA.selected(faDigits(selected.length))}</p>
	{/if}

	{#if status === 'error'}
		<ErrorPanel title={KIT_DATA.loadFailed} message={failure} onretry={retry} />
	{:else if status === 'ready' && rows.length === 0 && empty && !filters.length}
		{@render empty()}
	{:else if status === 'ready' && rows.length === 0 && noMatch}
		{@render noMatch()}
	{:else if status === 'ready' && rows.length === 0}
		<EmptyState title={KIT_DATA.noRows} text={filters.length ? KIT_DATA.noRowsText : undefined} icon="table" />
	{:else if drawRows && rows.length}
		{@render drawRows({ rows, columns: shown })}
	{:else}
		<div class="scroller">
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<table
				bind:this={grid}
				role="grid"
				aria-label={label}
				aria-busy={busy || undefined}
				aria-multiselectable={selectable || undefined}
				aria-rowcount={-1}
				class:busy
				onkeydown={onkey}
				{onfocusin}
			>
				<thead>
					<!-- explicit roles: the card layout (display: block) must not drop table semantics -->
					<!-- svelte-ignore a11y_no_redundant_roles -->
					<tr role="row" aria-rowindex={1}>
						{#if selectable}
							<th role="columnheader" class="sel sticky" data-r="0" data-c="0">
								<input
									type="checkbox"
									aria-label={KIT_DATA.selectPage}
									checked={allOnPage}
									indeterminate={someOnPage && !allOnPage}
									onchange={togglePage}
								/>
							</th>
						{/if}
						{#each shown as c, i (c.key)}
							<th
								role="columnheader"
								class:sticky={i === 0}
								class:first={i === 0}
								class:sortable={c.sortable}
								data-r="0"
								data-c={i + firstData}
								aria-sort={ariaSort(c)}
							>
								{#if c.sortable}
									<button type="button" class="sort" onclick={() => toggleSort(c)}>
										<span>{c.label}</span>
										<svg class="arrow" class:on={sort === c.key} class:desc={sort === c.key && desc} viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"
											><path d="M6 2.5 10 8H2Z" /></svg
										>
									</button>
								{:else}
									<span class="plain">{c.label}</span>
								{/if}
							</th>
						{/each}
						{#if rowAction}
							<th role="columnheader" class="act" data-r="0" data-c={shown.length + firstData}>
								<span class="kit-visually-hidden">{rowActionLabel}</span>
							</th>
						{/if}
					</tr>
				</thead>
				<tbody>
					{#if status === 'loading' && rows.length === 0}
						{#each [0, 1, 2] as i (i)}
							<!-- svelte-ignore a11y_no_redundant_roles -->
							<tr role="row" class="skeleton-row">
								<td role="gridcell" colspan={colCount}><Skeleton lines={1} /></td>
							</tr>
						{/each}
					{:else}
						{#each rows as row, ri (row.key)}
							{@const isSel = selected.includes(row.key)}
							<!-- svelte-ignore a11y_no_redundant_roles -->
							<tr role="row" aria-rowindex={ri + 2} aria-selected={selectable ? isSel : undefined} class:selected={isSel}>
								{#if selectable}
									<td role="gridcell" class="sel sticky" data-r={ri + 1} data-c="0">
										<input type="checkbox" aria-label={KIT_DATA.selectRow(rowName(row))} checked={isSel} onchange={() => toggleRow(row.key)} />
									</td>
								{/if}
								{#each shown as c, ci (c.key)}
									{@const cell = row.cells[c.key]}
									<td
										role="gridcell"
										class:sticky={ci === 0}
										class:first={ci === 0}
										class:num={c.kind === 'integer' || c.kind === 'real'}
										data-r={ri + 1}
										data-c={ci + firstData}
										data-label={c.label}
										data-state={cell?.state}
									>
										{#if cell?.state === 'masked'}
											<span class="mask"
												><span aria-hidden="true">••••••</span><span class="kit-visually-hidden">{KIT_DATA.maskedLabel}</span></span
											>
											{#if reveal}{@render reveal({ row, column: c })}{/if}
										{:else if cell?.state === 'hidden'}
											<span class="hidden-cell">{KIT_DATA.hidden}</span>
										{:else if cell && c.show}
											<span class="v"><KindValue value={cell.value} show={c.show} /></span>
										{:else if cell && cell.value === null}
											<span class="null"><span aria-hidden="true">—</span><span class="kit-visually-hidden">{KIT_DATA.empty}</span></span>
										{:else}
											<span class="v"
												>{#if rowHref && c.key === linked}<Link href={rowHref(row)}><bdi>{cellText(cell, c.kind)}</bdi></Link>{:else}<bdi>{cellText(cell, c.kind)}</bdi>{/if}</span
											>
										{/if}
									</td>
								{/each}
								{#if rowAction}
									<td role="gridcell" class="act" data-r={ri + 1} data-c={shown.length + firstData}>
										{@render rowAction({ row, name: rowName(row) })}
									</td>
								{/if}
							</tr>
						{/each}
					{/if}
				</tbody>
			</table>
		</div>
		{#if busy && rows.length === 0}<p class="kit-visually-hidden" role="status">{KIT_DATA.loadingRows}</p>{/if}
	{/if}

	{#if status !== 'error' && (page > 0 || next)}
		<nav class="pager" aria-label="{KIT_DATA.pagination} {label}">
			<Button onclick={goPrev} disabled={page === 0 || busy}>{KIT_DATA.prevPage}</Button>
			<span aria-live="polite">{KIT_DATA.page(faDigits(page + 1))}</span>
			<Button onclick={goNext} disabled={!next || busy}>{KIT_DATA.nextPage}</Button>
		</nav>
	{/if}
</div>

<style>
	.dt {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
		color: var(--color-text-default);
	}
	.toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
	}
	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.chip {
		display: inline-flex;
		align-items: center;
		gap: 0.15rem;
		padding-inline-start: 0.75rem;
		border-radius: var(--radius-pill);
		background: var(--color-surface-selected);
		font-size: var(--font-size-sm);
	}
	.chip-x {
		display: inline-grid;
		place-items: center;
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
		border: 0;
		border-radius: var(--radius-pill);
		background: transparent;
		color: inherit;
		cursor: pointer;
	}
	.chip-x path {
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
	}
	.chip-x:hover {
		background: var(--color-surface-hover);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin-inline-start: auto;
	}
	.panel {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 13rem), 1fr));
		column-gap: 1rem;
		align-items: end;
		margin: 0;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	.panel-actions {
		display: flex;
		gap: 0.5rem;
		margin-block-end: var(--space-gap-stack);
	}
	.pick {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-block-size: var(--size-touch);
		cursor: pointer;
	}
	.pick input {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		margin: 0;
		accent-color: var(--color-surface-inverse);
	}
	.pick input:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 3px;
	}
	.cols legend {
		font-weight: 700;
		padding-inline: 0.25rem;
	}
	.selection {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.scroller {
		overflow-x: auto;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	table {
		inline-size: 100%;
		border-collapse: separate;
		border-spacing: 0;
		font-size: var(--font-size-sm);
	}
	table.busy tbody {
		opacity: 0.55;
	}
	th,
	td {
		text-align: start;
		padding: 0 0.75rem;
		block-size: var(--size-touch);
		border-block-end: 1px solid var(--color-border-default);
		white-space: nowrap;
		max-inline-size: 22rem;
		overflow: hidden;
		text-overflow: ellipsis;
		background: var(--color-surface-raised);
	}
	tbody tr:last-child td {
		border-block-end: 0;
	}
	thead th {
		position: sticky;
		inset-block-start: 0;
		font-weight: 700;
		background: var(--color-surface-sunken);
	}
	.sticky {
		position: sticky;
		inset-inline-start: 0;
		z-index: 1;
	}
	thead .sticky {
		z-index: 2;
	}
	/* when a selection column exists, the first data column sticks right after it */
	.sel + .first {
		inset-inline-start: 3rem;
	}
	.first {
		font-weight: 600;
		border-inline-end: 1px solid var(--color-border-default);
	}
	.sel {
		inline-size: 3rem;
		min-inline-size: 3rem;
		padding: 0;
		text-align: center;
	}
	.sel input {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		margin: 0;
		accent-color: var(--color-surface-inverse);
		vertical-align: middle;
	}
	tr.selected td {
		background: var(--color-surface-selected);
	}
	tbody tr:hover td {
		background: var(--color-surface-hover);
	}
	td.num {
		font-variant-numeric: tabular-nums;
	}
	/* the row action: as narrow as its button, at the row's end */
	.act {
		inline-size: 1%;
		padding-inline: 0.25rem;
		text-align: end;
		overflow: visible;
	}
	.act :global(.btn) {
		padding-inline: 0;
	}
	th:focus-visible,
	td:focus-visible,
	th :focus-visible,
	td :focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.sort {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		min-block-size: var(--size-touch);
		inline-size: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
	}
	.arrow {
		fill: currentColor;
		opacity: 0.3;
	}
	.arrow.on {
		opacity: 1;
	}
	.arrow.desc {
		transform: rotate(180deg);
	}
	.mask {
		letter-spacing: 0.1em;
		color: var(--color-text-muted);
		margin-inline-end: 0.5rem;
	}
	.hidden-cell,
	.null {
		color: var(--color-text-muted);
	}
	.pager {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1rem;
		font-size: var(--font-size-sm);
	}

	/* phones (narrow containers): each row is a card */
	@container (max-width: 40rem) {
		.scroller {
			overflow: visible;
			border: 0;
			background: transparent;
		}
		table,
		thead,
		tbody,
		tr,
		th,
		td {
			display: block;
		}
		thead tr {
			display: flex;
			flex-wrap: wrap;
			gap: 0.25rem 0.5rem;
			align-items: center;
			position: relative;
			margin-block-end: 0.5rem;
		}
		thead th {
			position: static;
			background: transparent;
			border: 0;
			padding: 0 0.25rem;
			max-inline-size: none;
		}
		/* A head with nothing to press is not drawn on a phone (each cell says its column), but it stays
		   a head: its row is never empty for a screen reader, and it shows itself while it has the focus. */
		thead th:not(.sortable, .sel, :focus) {
			position: absolute;
			inline-size: 1px;
			block-size: 1px;
			min-inline-size: 0;
			padding: 0;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
		thead .sel {
			inline-size: auto;
			min-inline-size: var(--size-touch);
		}
		.sort {
			inline-size: auto;
			padding-inline: 0.6rem;
			border: 1px solid var(--color-border-default);
			border-radius: var(--radius-pill);
			background: var(--color-surface-raised);
		}
		tbody tr {
			position: relative;
			margin-block-end: 0.75rem;
			padding: 0.5rem 0.75rem;
			border: 1px solid var(--color-border-default);
			border-radius: var(--radius-card);
			background: var(--color-surface-raised);
		}
		tbody tr.skeleton-row {
			padding: 1rem;
		}
		tbody td {
			display: grid;
			grid-template-columns: minmax(6rem, 38%) 1fr;
			gap: 0.5rem;
			align-items: center;
			position: static;
			block-size: auto;
			min-block-size: 2.25rem;
			max-inline-size: none;
			padding: 0.25rem 0;
			white-space: normal;
			overflow-wrap: anywhere;
			border-block-end: 1px dashed var(--color-border-default);
			background: transparent;
		}
		tbody td:last-child {
			border-block-end: 0;
		}
		tbody td[data-label]::before {
			content: attr(data-label);
			color: var(--color-text-muted);
			font-weight: 400;
		}
		tbody td.first {
			display: block;
			font-size: var(--font-size-md);
			border-inline-end: 0;
			padding-inline-end: var(--size-touch);
		}
		tbody td.first::before {
			content: none;
		}
		tbody td.sel {
			position: absolute;
			inset-block-start: 0.25rem;
			inset-inline-start: auto;
			inset-inline-end: 0.25rem;
			display: grid;
			place-items: center;
			inline-size: var(--size-touch);
			block-size: var(--size-touch);
			border: 0;
		}
		tbody td.act {
			position: absolute;
			inset-block-start: 0.25rem;
			inset-inline-start: auto;
			inset-inline-end: 0.25rem;
			display: grid;
			place-items: center;
			inline-size: auto;
			min-block-size: var(--size-touch);
			padding: 0;
			border: 0;
		}
		tbody tr:has(td.act) td.first {
			padding-inline-end: calc(var(--size-touch) + 0.75rem);
		}
		tbody td.sel ~ td.act {
			inset-inline-end: calc(0.25rem + var(--size-touch));
		}
		tr.selected,
		tbody tr:hover {
			background: var(--color-surface-selected);
		}
		tr.selected td,
		tbody tr:hover td {
			background: transparent;
		}
	}
</style>
