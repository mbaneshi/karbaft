<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { ErrorPanel, Link, PageHeader } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { entryById, fixtureAttrs, fixtureView } from '$lib/components/catalog';
	import { views, type ViewDefinition, type ViewOffer } from '$lib/api/views';
	import { KIT } from '$lib/messages/kit';
	import { localTree } from '$lib/screens';
	import { galleryReads } from '$lib/view/galleryReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Gate from '../Gate.svelte';

	/** One catalog entry, rendered only from its description: facts, then every fixture. */
	const entry = $derived(entryById(page.params.id ?? ''));
	/**
	 * `?view=tree` draws each fixture from its view Definition through
	 * `ViewTree`; `?view=compare` draws both side by side (UI primitives stage
	 * 6b-1). Reached only from the closed facts, so the page draws as before.
	 * In a browser whose own switch for screen documents is on (stage 6b-2),
	 * the tree is the default drawing; `?view=` still wins.
	 */
	const mode = $derived(page.url.searchParams.get('view') ?? (localTree() ? 'tree' : null));
	let defs = $state<ViewDefinition[] | null>(null);
	let offers = $state<Record<string, ViewOffer>>({});
	const def = $derived(defs?.find((d) => d.type === entry?.definition));
	const fromTree = $derived(!!entry?.definition && (mode === 'tree' || mode === 'compare'));

	$effect(() => {
		if (entry?.definition && !defs) views().then(
				(r) => {
					offers = r.offers;
					defs = r.views;
				},
				() => (defs = [])
			);
	});

	/** A Definition's fields for the facts: name, type, required, fact. */
	function fieldsOf(d: ViewDefinition) {
		const req = d.schema.required ?? [];
		return Object.entries(d.schema.properties ?? {}).map(([name, f]) => ({
			name,
			type: Array.isArray(f.type) ? f.type.join(' | ') : (f.type ?? ('anyOf' in f ? 'one of' : 'any')),
			required: req.includes(name),
			fact: (f as Record<string, unknown>)['x-fact'] === true
		}));
	}

	/** What the assistant may put in each fact of this view; undefined: it never places the view. */
	const offer = $derived(def && offers[def.type]);

	const nodeOf = (id: string) => def?.fixtures.find((x) => x.id === id)?.node;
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
				{#if entry.definition}
					<dt>definition</dt>
					<dd>
						<code>{entry.definition}</code>
						<a href="?view=tree" dir="rtl">{KIT.treeView}</a>
						<a href="?view=compare" dir="rtl">{KIT.compareView}</a>
						{#if def}
							<ul>
								{#each fieldsOf(def) as p (p.name)}<li><code>{p.name}{p.required ? '' : '?'}: {p.type}{p.fact ? ' (x-fact)' : ''}</code></li>{/each}
							</ul>
						{/if}
					</dd>
					{#if def}
						<dt>assistant</dt>
						<dd>
							{#if !offer}not offered{:else if !Object.keys(offer.facts).length}offered; no fact to fill{:else}offered
								<ul>
									{#each Object.entries(offer.facts) as [prop, fits] (prop)}<li><code>{prop} ← {fits.join(' | ')}</code></li>{/each}
								</ul>{/if}
						</dd>
					{/if}
				{:else}
					<dt>props</dt>
					<dd>
						<ul>
							{#each entry.props ?? [] as p (p.name)}<li><code>{p.name}{p.required ? '' : '?'}: {p.type}</code> — {p.doc}</li>{/each}
						</ul>
					</dd>
				{/if}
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

		{#if !fromTree}
			{#each entry.fixtures as f (f.id)}
				{@const V = fixtureView(entry, f)}
				<section class="fixture" aria-labelledby="fx-{f.id}" {...fixtureAttrs(f)}>
					<h2 id="fx-{f.id}">{f.label}</h2>
					<V {...f.props} />
				</section>
			{/each}
		{:else if def}
			{#each entry.fixtures as f (f.id)}
				{@const V = fixtureView(entry, f)}
				{@const node = nodeOf(f.id)}
				<section class="fixture" aria-labelledby="fx-{f.id}" data-view={mode} {...fixtureAttrs(f)}>
					<h2 id="fx-{f.id}">{f.label}</h2>
					{#if mode === 'compare'}
						<div class="compare">
							<div><V {...f.props} /></div>
							<div>{#if node}<ViewTree root={{ id: '', type: 'view', children: [node] }} reads={galleryReads} />{/if}</div>
						</div>
					{:else if node}
						<ViewTree root={{ id: '', type: 'view', children: [node] }} reads={galleryReads} />
					{/if}
				</section>
			{/each}
		{/if}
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
	.compare {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--space-gap-stack);
	}
</style>
