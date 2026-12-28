<script lang="ts">
	import { Ltr } from '$lib/components';
	import type { FieldChange } from './logic';
	import { INBOX } from './messages';
	import PlainText from './PlainText.svelte';
	import PlainValue from './PlainValue.svelte';
	import { isEmpty } from './text';

	/**
	 * The fields a proposal would change, before and after. `labels` are the
	 * record's own field labels where the dashboard has them; a field without
	 * one shows its name. Values can be model text: rendered as text only.
	 */
	let {
		changes,
		labels = {},
		kind = '',
		title = '',
		id = null,
		deleting = false,
		comparable = true
	}: {
		changes: FieldChange[];
		labels?: Record<string, string>;
		/** The record type's own label («پرسش»), when the dashboard has it. */
		kind?: string;
		/** The record's title, read from the record itself. */
		title?: string;
		/** The record's id; `null` for a record that does not exist yet. */
		id?: string | null;
		/** The command deletes the record: said in words, whatever the table can show. */
		deleting?: boolean;
		/** The stored record was readable; only then does an empty list mean "no change". */
		comparable?: boolean;
	} = $props();
</script>

<!-- Which record: its own title and id, never only the summary's word for it. -->
<p class="record" data-testid="preview-record">
	<span class="sub">{kind || INBOX.record}:</span>
	{#if title}<strong dir="auto"><PlainText text={title} /></strong>{/if}
	{#if id}<Ltr code text={id} />{:else}<span class="sub">({INBOX.newRecord})</span>{/if}
</p>
{#if deleting}<p class="deletes" data-testid="preview-deletes">{INBOX.deletes}</p>{/if}
{#if changes.length === 0}
	{#if !deleting && comparable}<p class="sub" data-testid="preview-no-change">{INBOX.noChange}</p>{/if}
{:else}
<table class="preview" data-testid="preview">
	<caption class="sub">{INBOX.previewTitle}</caption>
	<thead>
		<tr>
			<th scope="col">{INBOX.field}</th>
			<th scope="col">{INBOX.before}</th>
			<th scope="col">{INBOX.after}</th>
		</tr>
	</thead>
	<tbody>
		{#each changes as c (c.field)}
			<tr>
				<th scope="row">
					{#if labels[c.field]}<span>{labels[c.field]}</span>{:else}<Ltr code text={c.field} />{/if}
				</th>
				<td class="before">
					<PlainValue value={c.before} {labels} />
				</td>
				{#if !deleting && isEmpty(c.after) && !isEmpty(c.before)}
					<td class="removed">{INBOX.removed(labels[c.field] ?? c.field)}</td>
				{:else}
					<td class="after"><PlainValue value={c.after} {labels} /></td>
				{/if}
			</tr>
		{/each}
	</tbody>
</table>
{/if}

<style>
	.record,
	.deletes {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.deletes {
		color: var(--color-state-danger);
	}
	.preview {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
		overflow-wrap: anywhere;
	}
	caption {
		text-align: start;
		padding-block-end: 0.25rem;
	}
	th,
	td {
		text-align: start;
		vertical-align: top;
		padding: 0.25rem 0.5rem;
		border-block-start: 1px solid var(--color-border-default);
	}
	thead th {
		border-block-start: 0;
		font-weight: 600;
	}
	tbody th {
		font-weight: 400;
		white-space: nowrap;
	}
	.sub {
		color: var(--color-text-muted);
	}
	/* On a phone fixed shares: a long value must not squeeze the others to a letter a line, and it gets the most room. */
	@media (max-width: 40rem) {
		.preview {
			table-layout: fixed;
		}
		thead th:nth-child(1) {
			inline-size: 25%;
		}
		thead th:nth-child(2) {
			inline-size: 30%;
		}
		thead th:nth-child(3) {
			inline-size: 45%;
		}
		tbody th {
			white-space: normal;
		}
	}
	.before {
		color: var(--color-state-danger);
	}
	.after {
		color: var(--color-state-success);
	}
	.removed {
		color: var(--color-state-warning);
	}
</style>
