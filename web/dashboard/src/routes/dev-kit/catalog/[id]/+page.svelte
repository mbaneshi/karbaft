<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { ErrorPanel, Link, PageHeader } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { entryById, fixtureAttrs, fixtureView } from '$lib/components/catalog';
	import Gate from '../Gate.svelte';

	/** One catalog entry, rendered only from its description: facts, then every fixture. */
	const entry = $derived(entryById(page.params.id ?? ''));
</script>

<Gate>
	{#if !entry}
		<ErrorPanel title="پیدا نشد" message="این جزء در فهرست نیست." />
	{:else}
		<PageHeader title={entry.title} description="{faDigits(entry.fixtures.length)} نمونه، ساخته‌شده فقط از توصیف این جزء.">
			{#snippet actions()}<Link href="{base}/dev-kit/catalog">همهٔ اجزا</Link>{/snippet}
		</PageHeader>

		<details class="facts">
			<summary>توصیف <span dir="ltr">{entry.id} v{entry.version}</span></summary>
			<dl dir="ltr">
				<dt>summary</dt>
				<dd>{entry.summary}</dd>
				<dt>kind / surface</dt>
				<dd>{entry.kind} / {entry.surface}</dd>
				{#if entry.data}
					<dt>data</dt>
					<dd>{entry.data.shape}: {entry.data.fields}{entry.data.source ? ` (${entry.data.source})` : ''}</dd>
				{/if}
				{#if entry.operations}
					<dt>commands</dt>
					<dd>
						<ul>
							{#each entry.operations.commands as c (c.name)}<li><code>{c.name}({c.input}) → {c.output}</code></li>{/each}
						</ul>
					</dd>
					<dt>errors</dt>
					<dd>
						<ul>
							{#each entry.operations.errors as e (e.code)}<li><code>{e.code}</code> — <span dir="rtl">{e.message}</span></li>{/each}
						</ul>
					</dd>
				{/if}
				<dt>props</dt>
				<dd>
					<ul>
						{#each entry.props as p (p.name)}<li><code>{p.name}{p.required ? '' : '?'}: {p.type}</code> — {p.doc}</li>{/each}
					</ul>
				</dd>
				<dt>variants</dt>
				<dd>{entry.variants.join(', ')}</dd>
				{#if entry.slots.length}<dt>slots</dt><dd>{entry.slots.join(', ')}</dd>{/if}
				<dt>reads</dt>
				<dd>{entry.reads.join(', ')}</dd>
				<dt>phone</dt>
				<dd>{entry.phone}</dd>
				<dt>motion</dt>
				<dd>none: {entry.motion.none} full: {entry.motion.full}</dd>
				{#if entry.keyboard}<dt>keyboard</dt><dd>{entry.keyboard}</dd>{/if}
				<dt>permissions</dt>
				<dd>{entry.permissions.length ? entry.permissions.join(', ') : '—'}</dd>
			</dl>
		</details>

		{#each entry.fixtures as f (f.id)}
			{@const V = fixtureView(entry, f)}
			<section class="fixture" aria-labelledby="fx-{f.id}" {...fixtureAttrs(f)}>
				<h2 id="fx-{f.id}">{f.label}</h2>
				<V {...f.props} />
			</section>
		{/each}
	{/if}
</Gate>

<style>
	.facts {
		margin-block-end: var(--space-gap-stack);
		padding: 0.25rem var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		font-size: var(--font-size-sm);
	}
	summary {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		cursor: pointer;
		font-weight: 700;
	}
	summary:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	dl {
		text-align: left;
		margin: 0 0 0.75rem;
	}
	dt {
		font-weight: 700;
		margin-block-start: 0.5rem;
	}
	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
	dd ul {
		margin: 0;
		padding-inline-start: 1rem;
	}
	.fixture {
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		padding: var(--space-inset-card);
		margin-block-end: var(--space-gap-stack);
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
</style>
