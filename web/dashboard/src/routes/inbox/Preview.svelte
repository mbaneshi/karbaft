<script lang="ts">
	import { Ltr } from '$lib/components';
	import type { FieldChange } from './logic';
	import { INBOX } from './messages';

	/**
	 * The fields a proposal would change, before and after. `labels` are the
	 * record's own field labels where the dashboard has them; a field without
	 * one shows its name. Values can be model text: rendered as text only.
	 */
	let { changes, labels = {} }: { changes: FieldChange[]; labels?: Record<string, string> } = $props();

	const show = (v: unknown): string => (typeof v === 'string' ? v : JSON.stringify(v));
</script>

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
					{#if c.before === undefined}<span class="sub">{INBOX.empty_value}</span>{:else}<span dir="auto">{show(c.before)}</span>{/if}
				</td>
				<td class="after">
					{#if c.after === undefined}<span class="sub">{INBOX.empty_value}</span>{:else}<span dir="auto">{show(c.after)}</span>{/if}
				</td>
			</tr>
		{/each}
	</tbody>
</table>

<style>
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
	.before {
		color: var(--color-state-danger);
	}
	.after {
		color: var(--color-state-success);
	}
</style>
