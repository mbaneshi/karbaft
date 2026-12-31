<script lang="ts">
	import { beforeNavigate } from '$app/navigation';
	import { COMMA } from '$lib/i18n';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { downloadUrl } from '$lib/api/storage';
	import { Badge, Button, EmptyState, ErrorPanel, Link, Ltr, PageHeader, Skeleton, TextField, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import Color from '$lib/widgets/Color.svelte';
	import Textarea from '$lib/widgets/Textarea.svelte';
	import Preview from '../Preview.svelte';
	import TemplateFields from '../TemplateFields.svelte';
	import { refusedSlot } from '../template';
	import { change, exportCarousel, type ExportedFile, loadCarousel, siteColors } from '../data';
	import { type Composition, editable, MAX_PAGES, newPage, opsFor, type Page, pagesOf, stampOf, withIds, withTracks } from '../logic';
	import { STUDIO } from '../messages';
	import { signInAgain } from '$lib/signInAgain.svelte';

	/**
	 * One carousel: its pages side by side as the server draws them, the
	 * chosen page's title, text and background, and the export. Every edit is
	 * saved a moment after typing stops (one `studio_composition.change` on
	 * the version this screen holds); a page's picture follows what is saved of it.
	 * Leaving the screen sends what is still waiting instead of dropping it.
	 */
	const id = $derived(page.params.id ?? '');

	let title = $state('');
	let doc = $state<Composition | null>(null);
	let version = $state(0);
	/** The pages as stored, and as on screen. */
	let stored = $state.raw<Page[]>([]);
	let pages = $state<Page[]>([]);
	let chosen = $state(0);
	let failure = $state('');
	let attempt = $state(0);
	let status = $state<'saved' | 'unsaved' | 'saving' | 'conflict'>('saved');
	let saveError = $state('');
	/** The slot the last save was refused for, by its page. */
	let refused = $state.raw<{ key: string; slot: string; text: string }>();
	let exporting = $state(false);
	let files = $state<ExportedFile[]>([]);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);
	const canEdit = $derived(doc !== null && editable(doc));
	const ratio = $derived(doc?.canvas ? `${doc.canvas.width} / ${doc.canvas.height}` : '4 / 5');
	const current = $derived(pages[chosen]);
	let strip = $state<HTMLOListElement>();
	/** On a phone the pages are one row: keep the chosen one in sight. */
	$effect(() => {
		strip?.children[chosen]?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
	});
	/** The site's own brand colours, offered before any other; none when they cannot be read. */
	let brand = $state<{ label: string; hex: string }[]>([]);
	$effect(() => {
		siteColors().then(
			(c) => (brand = c),
			() => {}
		);
	});

	function paint(hex: string) {
		pages[chosen].background = hex.toUpperCase();
		touch();
	}

	async function load() {
		failure = '';
		clearTimeout(timer);
		try {
			const c = await loadCarousel(id);
			title = c.title;
			doc = c.document;
			version = c.version;
			stored = pagesOf(c.document);
			pages = stored.map((p) => ({ ...p }));
			chosen = Math.min(chosen, Math.max(0, pages.length - 1));
			status = 'saved';
			saveError = '';
			refused = undefined;
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void id;
		void attempt;
		void load();
	});
	/** Where each page on screen sits in the stored carousel; absent until it is saved. */
	const storedAt = $derived(new Map(stored.map((p, n) => [p.key, n])));
	/** What each saved page's picture was asked for; a reload (`attempt`) asks again. */
	const stamps = $derived(new Map(stored.map((p) => [p.key, stampOf(p, attempt)])));
	/** Set once the screen is being left: what is waiting is sent at once, with no timer. */
	let leaving = false;

	/** An edit happened: save once typing has stopped. */
	function touch() {
		if (status === 'conflict') return;
		if (status !== 'saving') status = 'unsaved';
		clearTimeout(timer);
		timer = setTimeout(() => void save(), 600);
	}

	async function save() {
		clearTimeout(timer);
		if (!doc || status === 'saving' || status === 'conflict') return;
		const held = doc;
		const sent = pages.map((p) => ({ ...p }));
		const ops = opsFor(held, stored, sent);
		if (ops.length === 0) {
			status = 'saved';
			return;
		}
		status = 'saving';
		saveError = '';
		refused = undefined;
		try {
			// The answer's version is the next base. What was sent, with the ids
			// the ops gave its new items, is what is stored: no second read whose
			// failure could leave this screen on a stale base.
			const out = await change(id, version, ops);
			version = out.version;
			const now = withIds(held, sent);
			stored = now;
			doc = withTracks(held);
			// What was typed during the save stays; the stored ids come in by key.
			const ids = new Map(now.map((p) => [p.key, p]));
			pages = pages.map((p) => ({ ...p, titleId: ids.get(p.key)?.titleId, bodyId: ids.get(p.key)?.bodyId }));
			status = 'saved';
			if (opsFor(doc, stored, pages).length > 0) {
				if (leaving) void save();
				else touch();
			}
		} catch (e) {
			if (e instanceof Problem && e.code === 'entity.conflict') {
				status = 'conflict';
			} else {
				status = 'unsaved';
				const at = e instanceof Problem ? refusedSlot(e.error_codes) : null;
				if (at && sent[at.page]) {
					refused = { key: sent[at.page].key, slot: at.slot, text: STUDIO.slotRefused(at.code) };
					saveError = `${STUDIO.saveFailed} ${STUDIO.pageN(at.page + 1)}${COMMA}${STUDIO.slot(at.slot)}: ${refused.text}`;
				} else saveError = `${STUDIO.saveFailed} ${message(e)}`;
			}
		}
	}

	/** The screen is being left or hidden: send what is waiting now. */
	function flush() {
		if (status === 'unsaved') void save();
	}
	// Signed in again over this page: what was not saved is sent once more.
	$effect(() => {
		signInAgain.self = () => save();
		return () => void (signInAgain.self = null);
	});
	beforeNavigate(() => {
		leaving = true;
		flush();
	});
	$effect(() => {
		const hidden = () => {
			if (document.visibilityState === 'hidden') flush();
		};
		document.addEventListener('visibilitychange', hidden);
		window.addEventListener('pagehide', flush);
		return () => {
			document.removeEventListener('visibilitychange', hidden);
			window.removeEventListener('pagehide', flush);
			leaving = true;
			flush();
		};
	});

	function addPage() {
		if (pages.length >= MAX_PAGES) {
			toasts.show(STUDIO.tooManyPages, 'danger');
			return;
		}
		const unique = `${Date.now().toString(36)}${Math.floor(Math.random() * 1296).toString(36)}`;
		const added = newPage(pages, unique);
		// A template page is a middle page: it goes before the closing one.
		const end = added.tpl && pages.at(-1)?.tpl?.layout === 'closing' ? pages.length - 1 : pages.length;
		pages = [...pages.slice(0, end), added, ...pages.slice(end)];
		chosen = end;
		touch();
	}

	function removePage() {
		pages = pages.filter((_, n) => n !== chosen);
		chosen = Math.max(0, Math.min(chosen, pages.length - 1));
		touch();
	}

	async function runExport() {
		exporting = true;
		try {
			const out = await exportCarousel(id);
			files = out.files;
			toasts.show(STUDIO.exported(out.files.length), 'success');
		} catch (e) {
			const why = e instanceof Problem && e.code?.startsWith('studio.render.') ? STUDIO.renderError(e.code) : message(e);
			toasts.show(`${STUDIO.exportFailed} ${why}`, 'danger');
		} finally {
			exporting = false;
		}
	}

	async function download(f: ExportedFile) {
		try {
			window.location.assign((await downloadUrl(f.id)).url);
		} catch (e) {
			toasts.show(`${STUDIO.downloadFailed} ${message(e)}`, 'danger');
		}
	}
</script>

{#if failure}
	<PageHeader title={STUDIO.title} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !doc}
	<PageHeader title={STUDIO.title} />
	<Skeleton lines={8} />
{:else}
	<PageHeader {title} description={STUDIO.previewHint}>
		{#snippet actions()}
			<span data-testid="save-status" aria-live="polite">
				{#if status === 'saved'}<Badge tone="success">{STUDIO.saved}</Badge>
				{:else if status === 'saving'}<Badge tone="info">{STUDIO.saving}</Badge>
				{:else if status === 'conflict'}<Badge tone="danger">{STUDIO.unsaved}</Badge>
				{:else}<Badge tone="warning">{STUDIO.unsaved}</Badge>{/if}
			</span>
			<Link href="{base}/studio">{STUDIO.back}</Link>
			<Button
				variant="primary"
				icon="images"
				loading={exporting}
				disabled={status !== 'saved' || pages.length === 0}
				title={status === 'saved' ? undefined : STUDIO.exportNeedsSave}
				onclick={runExport}>{exporting ? STUDIO.exporting : STUDIO.export}</Button
			>
		{/snippet}
	</PageHeader>

	{#if status === 'conflict'}
		<ErrorPanel message={STUDIO.conflict} onretry={() => void attempt++} />
	{:else if !canEdit}
		<p class="note">{STUDIO.notEditable}</p>
	{/if}
	{#if saveError}
		<div class="failed">
			<p class="note danger" role="alert">{saveError}</p>
			{#if status === 'unsaved'}<Button onclick={() => void save()}>{STUDIO.saveAgain}</Button>{/if}
		</div>
	{/if}

	<section aria-labelledby="studio-pages">
		<div class="bar">
			<h2 id="studio-pages">{STUDIO.pages}</h2>
			<Button icon="plus" disabled={!canEdit || status === 'conflict'} onclick={addPage}>{STUDIO.addPage}</Button>
		</div>
		{#if pages.length === 0}
			<EmptyState title={STUDIO.noPages} text={STUDIO.noPagesText} icon="images" />
		{:else}
			<ol class="strip" data-testid="pages" bind:this={strip}>
				{#each pages as p, n (p.key)}
					{@const at = storedAt.get(p.key)}
					<li>
						<button type="button" class="page" aria-current={n === chosen ? 'true' : undefined} onclick={() => (chosen = n)}>
							{#if at !== undefined}
								<!-- The picture of this page, by its own place in the saved carousel: never a neighbour's. -->
								<Preview {id} page={at} stamp={stamps.get(p.key) ?? ''} {ratio} />
							{:else}
								<div class="pending" style:aspect-ratio={ratio}><Skeleton lines={3} /></div>
							{/if}
							<span class="caption">{STUDIO.pageN(n + 1)}</span>
						</button>
					</li>
				{/each}
			</ol>
		{/if}
	</section>

	{#if current && canEdit}
		<section class="card" aria-labelledby="studio-edit" oninput={touch}>
			<div class="bar">
				<h2 id="studio-edit">{STUDIO.pageN(chosen + 1)}</h2>
				<Button variant="danger" icon="trash" disabled={status === 'conflict'} onclick={removePage}>{STUDIO.removePage}</Button>
			</div>
			{#key current.key}
				{#if current.tpl}
					<TemplateFields bind:page={pages[chosen].tpl!} refused={refused?.key === current.key ? refused : undefined} onchange={touch} />
				{:else}
					<TextField id="studio-title" label={STUDIO.pageTitle} bind:value={pages[chosen].title} maxlength={200} dir="auto" />
					<Textarea id="studio-body" label={STUDIO.pageBody} field={{ maxLength: 1500 }} bind:value={pages[chosen].body} />
					{#if brand.length}
						<fieldset class="brand">
							<legend>{STUDIO.siteColours}</legend>
							{#each brand as c (c.label)}
								<button type="button" class="chip" aria-pressed={current.background.toLowerCase() === c.hex.toLowerCase()} onclick={() => paint(c.hex)}>
									<span class="swatch" style:background-color={c.hex} aria-hidden="true"></span>
									{c.label}
								</button>
							{/each}
						</fieldset>
					{/if}
					<Color id="studio-bg" label={STUDIO.background} field={{}} bind:value={pages[chosen].background} />
				{/if}
			{/key}
		</section>
	{/if}

	{#if files.length}
		<section class="card" aria-labelledby="studio-files" data-testid="exported">
			<div class="bar">
				<h2 id="studio-files">{STUDIO.files}</h2>
				<Link href="{base}/files">{STUDIO.allFiles}</Link>
			</div>
			<ul class="files">
				{#each files as f (f.id)}
					<li>
						<Ltr text={f.filename} />
						<Button onclick={() => download(f)}>{STUDIO.download}</Button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
{/if}

<style>
	.failed {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	.failed p {
		margin: 0;
	}
	section {
		margin-block-end: var(--space-gap-section);
	}
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.note {
		color: var(--color-text-muted);
	}
	.danger {
		color: var(--color-state-danger);
	}
	.strip {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
		gap: var(--space-gap-stack);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/* A phone: one row that scrolls sideways, two pages to a screen. */
	@media (max-width: 40rem) {
		.strip {
			grid-template-columns: none;
			grid-auto-flow: column;
			grid-auto-columns: calc((100% - var(--space-gap-stack)) / 2);
			overflow-x: auto;
			scroll-snap-type: inline mandatory;
		}
		.strip li {
			min-inline-size: 0;
			scroll-snap-align: start;
		}
	}
	.brand {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		padding: 0;
		margin-block-end: 0.35rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.chip {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		padding: 0.35rem 0.75rem;
		font: inherit;
		color: inherit;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		cursor: pointer;
	}
	.chip[aria-pressed='true'] {
		border-color: var(--color-accent-default);
		background: var(--color-surface-selected);
	}
	.chip:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.swatch {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		border-radius: var(--radius-pill);
		border: 1px solid var(--color-border-strong);
	}
	.page {
		display: grid;
		gap: 0.5rem;
		inline-size: 100%;
		padding: 0.5rem;
		font: inherit;
		color: inherit;
		text-align: center;
		background: var(--color-surface-raised);
		border: 2px solid var(--color-border-default);
		border-radius: var(--radius-card);
		cursor: pointer;
	}
	.page:hover {
		background: var(--color-surface-hover);
	}
	.page[aria-current='true'] {
		border-color: var(--color-accent-default);
		background: var(--color-surface-selected);
	}
	.page:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.pending {
		display: grid;
		place-items: center;
		border: 1px dashed var(--color-border-strong);
		border-radius: var(--radius-card);
	}
	.caption {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.card {
		display: grid;
		gap: var(--space-gap-stack);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.card .bar {
		margin: 0;
	}
	.files {
		display: grid;
		gap: var(--space-gap-inline);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.files li {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
	}
</style>
