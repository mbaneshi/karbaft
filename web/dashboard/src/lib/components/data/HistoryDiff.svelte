<script lang="ts">
	import type { ColumnKind, HistoryEntry } from '$lib/api/daftar';
	import { COMMA } from '$lib/i18n';
	import { jalali } from '$lib/jalali';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import Badge from '../Badge.svelte';
	import EmptyState from '../EmptyState.svelte';
	import { faDigits } from '../digits';
	import JsonView from './JsonView.svelte';
	import { diffCells, pairs, type Change } from './diff';
	import { valueText } from './format';

	/**
	 * A row's history (Daftar `RowHistory`), newest first: each version with
	 * its event, actor and Jalali time, and the fields that changed from the
	 * version before. Masked fields are named, never shown or compared;
	 * unchanged fields are counted. JSON values open in a `JsonView`.
	 */
	let {
		items,
		columns = {},
		title = KIT_DATA.historyOf
	}: {
		items: HistoryEntry[];
		/** Field labels and kinds, from the Daftar catalogue; the field name is the fallback label. */
		columns?: Record<string, { label?: string | null; kind?: ColumnKind }>;
		title?: string;
	} = $props();

	const list = $derived(pairs(items));
	const TONE = { created: 'success', updated: 'info', deleted: 'danger' } as const;
	const label = (f: string) => columns[f]?.label || f;
	const kind = (f: string): ColumnKind => columns[f]?.kind ?? 'text';
	const isJson = (f: string, v: unknown) => kind(f) === 'json' || (typeof v === 'object' && v !== null);
	const changes = (c: Change[]) => c.filter((x) => x.kind !== 'masked');
	const masked = (c: Change[]) => c.filter((x) => x.kind === 'masked').map((x) => label(x.field));
	function parsed(v: unknown): unknown {
		if (typeof v !== 'string') return v;
		try {
			return JSON.parse(v);
		} catch {
			return v;
		}
	}
	const fieldCount = (e: HistoryEntry) => Object.keys(e.cells).length;
</script>

{#snippet value(field: string, v: unknown)}
	{#if isJson(field, v)}
		<JsonView value={parsed(v)} label={label(field)} open={0} />
	{:else}
		<bdi>{valueText(v, kind(field))}</bdi>
	{/if}
{/snippet}

<div class="history">
	{#if list.length === 0}
		<EmptyState title={KIT_DATA.noHistory} />
	{:else}
		<ol aria-label={title}>
			{#each list as { entry, prev } (entry.version)}
				{@const all = diffCells(prev && entry.event !== 'created' ? prev.cells : null, entry.event === 'deleted' ? null : entry.cells)}
				{@const shownChanges = changes(all)}
				{@const hiddenFields = masked(all)}
				<li>
					<article aria-labelledby="h-{entry.version}">
						<header>
							<Badge tone={TONE[entry.event]}>{KIT_DATA.events[entry.event]}</Badge>
							<span id="h-{entry.version}" class="ver">{KIT_DATA.version(faDigits(entry.version))}</span>
							<span class="meta">{KIT_DATA.by(entry.actor)} · <time datetime={entry.at}>{jalali(entry.at)}</time></span>
						</header>
						{#if shownChanges.length}
							<table>
								<thead>
									<tr><th scope="col">{KIT_DATA.field}</th><th scope="col">{KIT_DATA.before}</th><th scope="col">{KIT_DATA.after}</th></tr>
								</thead>
								<tbody>
									{#each shownChanges as c (c.field)}
										<tr data-kind={c.kind}>
											<th scope="row">{label(c.field)}</th>
											<td class="before">
												<span class="cap" aria-hidden="true">{KIT_DATA.before}:</span>
												{#if c.kind === 'changed' || c.kind === 'removed'}
													{#if c.before.state === 'value'}<del>{@render value(c.field, c.before.value)}</del>{/if}
												{:else}<span class="none">—</span>{/if}
											</td>
											<td class="after">
												<span class="cap" aria-hidden="true">{KIT_DATA.after}:</span>
												{#if c.kind === 'changed' || c.kind === 'added'}
													{#if c.after.state === 'value'}<ins>{@render value(c.field, c.after.value)}</ins>{/if}
												{:else}<span class="none">—</span>{/if}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						{/if}
						<p class="foot">
							{#if hiddenFields.length}<span>{KIT_DATA.masked}: {hiddenFields.join(COMMA)}</span>{/if}
							{#if entry.event === 'updated'}
								{@const n = fieldCount(entry) - shownChanges.length - hiddenFields.length}
								{#if n > 0}<span>{KIT_DATA.unchanged(faDigits(n))}</span>{/if}
							{/if}
						</p>
					</article>
				</li>
			{/each}
		</ol>
	{/if}
</div>

<style>
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	article {
		container-type: inline-size;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}
	.ver {
		font-weight: 700;
	}
	.meta,
	.foot,
	.none {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.foot {
		margin: 0;
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1rem;
	}
	.foot:empty {
		display: none;
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
		table-layout: fixed;
	}
	th,
	td {
		text-align: start;
		vertical-align: top;
		padding: 0.4rem 0.5rem;
		border-block-end: 1px solid var(--color-border-default);
		overflow-wrap: anywhere;
	}
	thead th:first-child {
		inline-size: 28%;
	}
	del,
	ins {
		text-decoration: none;
		display: inline-block;
		padding: 0 0.25rem;
		border-radius: calc(var(--radius-control) / 2);
		max-inline-size: 100%;
	}
	del {
		background: color-mix(in srgb, var(--color-state-danger) 12%, var(--color-surface-raised));
	}
	ins {
		background: color-mix(in srgb, var(--color-state-success) 14%, var(--color-surface-raised));
	}
	.cap {
		display: none;
		color: var(--color-text-muted);
		margin-inline-end: 0.25rem;
	}
	/* phones: before and after stack under the field name */
	@container (max-width: 30rem) {
		thead {
			display: none;
		}
		tr {
			display: grid;
			grid-template-columns: 1fr;
			padding-block: 0.4rem;
			border-block-end: 1px solid var(--color-border-default);
		}
		th,
		td {
			border: 0;
			padding: 0.15rem 0;
		}
		.cap {
			display: inline;
		}
	}
</style>
