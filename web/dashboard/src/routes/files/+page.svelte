<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import {
		createShare,
		deleteFile,
		downloadUrl,
		listFiles,
		quota as loadQuota,
		revokeShare,
		shares as loadShares,
		uploadFile,
		UploadError,
		type Quota,
		type Share,
		type StoredFile
	} from '$lib/api/storage';
	import {
		Badge,
		Button,
		Dialog,
		EmptyState,
		ErrorPanel,
		Icon,
		Ltr,
		NumberField,
		PageHeader,
		Select,
		Skeleton,
		toasts
	} from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { FILES, PREVIEWABLE, bytes, typeName } from '$lib/messages/files';
	import { problemMessage } from '$lib/messages';
	import { PERM_ASSETS_WRITE, ensureAssets, getAsset, searchAssets, type AssetRow, type Filters, type Summary } from '$lib/api/assets';
	import { ASSETS } from '$lib/messages/assets';
	import { may } from '$lib/session.svelte';
	import BulkBar from '$lib/library/BulkBar.svelte';
	import FileGrid, { type Card } from '$lib/library/FileGrid.svelte';
	import FilterRail from '$lib/library/FilterRail.svelte';
	import Inspector from '$lib/library/Inspector.svelte';

	/**
	 * Files of the site and its users (#90): a grid of thumbnails (images)
	 * or type icons; a click opens a larger preview with the details; the
	 * actions (download, share link, delete) sit in each tile's small menu.
	 */
	let items = $state<StoredFile[]>([]);
	let next = $state<string | null>(null);
	let q = $state<Quota | null>(null);
	let loaded = $state(false);
	let loadError = $state('');
	let error = $state('');
	let progress = $state<{ sent: number; total: number } | null>(null);
	let busy = $state<string | null>(null);
	let input: HTMLInputElement | undefined = $state();

	// Share dialog
	let sharing = $state<StoredFile | null>(null);
	let shareOpen = $state(false);
	let hours = $state('24');
	let maxDownloads = $state<number | null>(null);
	let link = $state('');
	let fileShares = $state<Share[]>([]);

	// Delete dialog
	let deleting = $state<StoredFile | null>(null);
	let deleteOpen = $state(false);

	// Preview dialog
	let viewing = $state<StoredFile | null>(null);
	let viewOpen = $state(false);

	// The tile whose action menu is open, and images that have no preview.
	let menuFor = $state<string | null>(null);
	let noThumb = $state<Record<string, boolean>>({});

	// The library: what is said about each file, by its storage id. It stays
	// off, and the screen is as it was, for someone without the right or on a
	// site where the module is off.
	let library = $state(false);
	let assets = $state<Record<string, AssetRow>>({});
	let query = $state('');
	let filters = $state<Filters>({});
	let found = $state<Summary[] | null>(null);
	let selected = $state<string[]>([]);
	let describing = $state<AssetRow | null>(null);
	let describeOpen = $state(false);

	const searching = $derived(query.trim() !== '' || Object.values(filters).some(Boolean));

	/** A match whose file is not on a loaded page is shown from its description. */
	const fromMatch = (a: Summary): StoredFile => ({
		id: a.object_id,
		subject_id: 'site',
		kind: 'file',
		filename: a.filename || a.title,
		content_type: a.content_type || 'application/octet-stream',
		size_bytes: null,
		state: 'ready',
		created_at: '',
		expires_at: null
	});
	const matches = $derived(Object.fromEntries((found ?? []).map((a) => [a.object_id, a])));
	const shown = $derived.by(() => {
		if (searching && found) {
			const loadedFiles = new Map(items.map((f) => [f.id, f]));
			return found.map((a) => loadedFiles.get(a.object_id) ?? fromMatch(a));
		}
		return items.filter((f) => !assets[f.id]?.data.archived);
	});
	const file = (id: string) => shown.find((f) => f.id === id) ?? items.find((f) => f.id === id)!;

	/** What the library says of a file, from its row or from a match. */
	function said(id: string) {
		const row = assets[id];
		if (row) return { ...row.data, consent_status: row.consent_status };
		return matches[id];
	}

	function card(f: StoredFile): Card {
		const a = said(f.id);
		const marks: Card['marks'] = [];
		if (f.kind === 'media') marks.push({ text: FILES.media, tone: 'info', hint: FILES.mediaHint });
		if (f.subject_id !== 'site') marks.push({ text: ofChat(f) ? FILES.chatFile : FILES.userFile });
		if (a) {
			if (!a.title && !a.alt) marks.push({ text: ASSETS.needsDescription, tone: 'warning' });
			else if (!a.alt) marks.push({ text: ASSETS.noAlt, tone: 'warning' });
			if ((a.licence_kind ?? 'unknown') === 'unknown') marks.push({ text: ASSETS.licenceUnknown });
			if (a.consent_status === 'pending') marks.push({ text: ASSETS.consentPending, tone: 'warning' });
			if (a.archived) marks.push({ text: ASSETS.isArchived });
		}
		return {
			id: f.id,
			name: a?.title || f.filename,
			type: f.size_bytes === null ? typeName(f.content_type) : `${typeName(f.content_type)} · ${bytes(f.size_bytes)}`,
			icon: iconOf(f),
			preview: hasPreview(f) ? previewSrc(f, 320) : undefined,
			meta: f.created_at ? [day.format(new Date(f.created_at))] : [],
			marks,
			note: f.expires_at ? `${FILES.expires}: ${jalali(f.expires_at)}` : undefined,
			pickable: !!a
		};
	}
	const cards = $derived(shown.map(card));

	async function describeRows(files: StoredFile[]) {
		if (!may(PERM_ASSETS_WRITE)) return;
		try {
			const rows = await ensureAssets(files.map((f) => ({ object_id: f.id, filename: f.filename, content_type: f.content_type })));
			for (const r of rows) assets[r.object_id] = r;
			if (rows.length) library = true;
		} catch {
			library = false;
		}
	}

	let latest = 0;
	async function search() {
		const mine = ++latest;
		if (!searching) {
			found = null;
			return;
		}
		try {
			const rows = await searchAssets(query, filters);
			if (mine !== latest) return;
			found = rows;
		} catch {
			if (mine === latest) error = ASSETS.failed;
		}
	}
	$effect(() => {
		void query;
		void filters;
		// A pause in typing before asking.
		const t = setTimeout(search, 250);
		return () => clearTimeout(t);
	});

	async function changed() {
		await describeRows(items);
		await search();
	}

	const others = $derived(
		[...new Set([...Object.keys(assets), ...Object.keys(matches)])]
			.filter((id) => id !== describing?.object_id)
			.map((id) => ({ id, label: said(id)?.title || said(id)?.filename || id }))
	);

	async function describe(id: string) {
		menuFor = null;
		viewOpen = false;
		try {
			describing = await getAsset(id);
			describeOpen = true;
		} catch {
			error = ASSETS.failed;
		}
	}

	const hourOptions = Object.entries(FILES.hours).map(([value, label]) => ({ value, label }));
	const day = new Intl.DateTimeFormat('fa-IR-u-ca-persian', { dateStyle: 'medium' });

	/** The owner's preview of an image: a redirect to its closest smaller size. */
	const previewSrc = (f: StoredFile, w: number) => `/v1/storage/files/${encodeURIComponent(f.id)}/preview?w=${w}`;
	const hasPreview = (f: StoredFile) => PREVIEWABLE.includes(f.content_type) && !noThumb[f.id];
	const iconOf = (f: StoredFile) => (f.content_type.startsWith('image/') ? 'image' : f.content_type.startsWith('text/') || f.content_type === 'application/pdf' ? 'article' : 'file');
	const ofChat = (f: StoredFile) => f.subject_id.startsWith('chat:');
	const ownerOf = (f: StoredFile) => (f.subject_id === 'site' ? FILES.siteOwner : ofChat(f) ? FILES.chatOwner : FILES.userOwner(f.subject_id));

	function openView(f: StoredFile) {
		menuFor = null;
		viewing = f;
		viewOpen = true;
	}
	function askDelete(f: StoredFile) {
		menuFor = null;
		viewOpen = false;
		deleting = f;
		deleteOpen = true;
	}
	function toggleMenu(id: string) {
		menuFor = menuFor === id ? null : id;
	}
	function onwindowclick(e: MouseEvent) {
		if (menuFor && !(e.target as HTMLElement).closest('.menu-wrap')) menuFor = null;
	}
	function onwindowkey(e: KeyboardEvent) {
		if (e.key === 'Escape' && menuFor) {
			const id = menuFor;
			menuFor = null;
			document.getElementById(`more-${id}`)?.focus();
		}
	}

	function message(e: unknown): string {
		if (e instanceof UploadError) return FILES.uploadFailed;
		if (!(e instanceof Problem)) return NETWORK_ERROR;
		return problemMessage(e);
	}

	async function load(more = false) {
		loadError = '';
		try {
			const [list, quota] = await Promise.all([listFiles(more ? (next ?? undefined) : undefined), loadQuota()]);
			items = more ? [...items, ...list.items] : list.items;
			next = list.next;
			q = quota;
			loaded = true;
			await describeRows(list.items);
		} catch (e) {
			loadError = message(e);
		}
	}

	$effect(() => {
		load();
	});

	async function onpick(e: Event) {
		const file = (e.currentTarget as HTMLInputElement).files?.[0];
		if (!file) return;
		error = '';
		progress = { sent: 0, total: file.size };
		try {
			await uploadFile(file, (sent) => (progress = { sent, total: file.size }));
			toasts.show(FILES.uploaded, 'success');
			await load();
		} catch (err) {
			error = message(err);
		} finally {
			progress = null;
			if (input) input.value = '';
		}
	}

	async function download(f: StoredFile) {
		menuFor = null;
		busy = f.id;
		error = '';
		try {
			const { url } = await downloadUrl(f.id);
			window.location.assign(url);
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
	}

	async function openShare(f: StoredFile) {
		menuFor = null;
		viewOpen = false;
		sharing = f;
		link = '';
		hours = '24';
		maxDownloads = null;
		fileShares = [];
		shareOpen = true;
		try {
			fileShares = (await loadShares(f.id)).items;
		} catch {
			// the list is a convenience; creating a link still works
		}
	}

	async function makeShare() {
		if (!sharing) return;
		busy = 'share';
		error = '';
		try {
			const r = await createShare(sharing.id, Number(hours), maxDownloads);
			link = r.url;
			fileShares = [r.share, ...fileShares];
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
	}

	async function copyLink() {
		await navigator.clipboard?.writeText(link);
		toasts.show(FILES.copied, 'success');
	}

	async function revoke(s: Share) {
		busy = s.id;
		try {
			await revokeShare(s.id);
			fileShares = fileShares.map((x) => (x.id === s.id ? { ...x, revoked: true } : x));
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
	}

	async function confirmDelete() {
		if (!deleting) return;
		busy = deleting.id;
		try {
			await deleteFile(deleting.id);
			deleteOpen = false;
			const gone = deleting.id;
			found = found?.filter((a) => a.object_id !== gone) ?? null;
			selected = selected.filter((id) => id !== gone);
			toasts.show(FILES.deleted, 'success');
			await load();
		} catch (e) {
			error = message(e);
		} finally {
			busy = null;
		}
	}
</script>

<svelte:window onclick={onwindowclick} onkeydown={onwindowkey} />

<PageHeader title={FILES.title} description={FILES.intro}>
	{#snippet actions()}
		<input bind:this={input} class="kit-visually-hidden" type="file" tabindex="-1" aria-hidden="true" onchange={onpick} data-testid="file-input" />
		<Button variant="primary" icon="plus" loading={progress !== null} onclick={() => input?.click()}>{FILES.upload}</Button>
	{/snippet}
</PageHeader>

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if progress}
	<p role="status" data-testid="progress">{FILES.uploading(bytes(progress.sent), bytes(progress.total))}</p>
{/if}

{#if loadError}
	<ErrorPanel message={loadError} onretry={() => load()} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else}
	{#if q}
		<div class="quota">
			<span id="quota-label">{FILES.quotaLabel}</span>
			<meter aria-labelledby="quota-label" min="0" max={q.max_bytes} value={q.used_bytes + q.reserved_bytes}></meter>
			<span data-testid="quota">{FILES.quota(bytes(q.used_bytes + q.reserved_bytes), bytes(q.max_bytes))}</span>
		</div>
	{/if}
	{#if library && items.length > 0}
		<FilterRail bind:query bind:filters />
		{#if selected.length}
			<BulkBar ids={selected} ondone={changed} onclear={() => (selected = [])} />
		{/if}
	{/if}
	{#if items.length === 0}
		<div data-testid="empty"><EmptyState title={FILES.empty} text={FILES.emptyText} icon="folder" /></div>
	{:else if searching && found && found.length === 0}
		<p data-testid="no-match">{ASSETS.noMatch}</p>
	{:else}
		<FileGrid {cards} bind:selected onopen={(id) => openView(file(id))} onbroken={(id) => (noThumb[id] = true)}>
			{#snippet actions(c)}
				<div class="menu-wrap">
					<button
						type="button"
						class="kit-icon-btn more"
						id="more-{c.id}"
						aria-label={FILES.actions(c.name)}
						aria-expanded={menuFor === c.id}
						aria-controls="menu-{c.id}"
						onclick={() => toggleMenu(c.id)}><span aria-hidden="true">⋯</span></button
					>
					{#if menuFor === c.id}
						<ul class="menu" id="menu-{c.id}">
							<li><button type="button" onclick={() => openView(file(c.id))}>{FILES.preview}</button></li>
							{#if assets[c.id] || matches[c.id]}<li><button type="button" onclick={() => describe(c.id)}>{ASSETS.describe}</button></li>{/if}
							<li><button type="button" disabled={busy === c.id} onclick={() => download(file(c.id))}>{FILES.download}</button></li>
							<li><button type="button" onclick={() => openShare(file(c.id))}>{FILES.share}</button></li>
							<li><button type="button" class="danger" onclick={() => askDelete(file(c.id))}>{FILES.delete}</button></li>
						</ul>
					{/if}
				</div>
			{/snippet}
		</FileGrid>
		{#if next && !searching}<Button onclick={() => load(true)}>{FILES.more}</Button>{/if}
	{/if}
{/if}

<Dialog bind:open={viewOpen} title={viewing?.filename ?? FILES.preview}>
	{#if viewing}
		<div class="view">
			{#if hasPreview(viewing)}
				<img class="large" src={previewSrc(viewing, 1280)} alt={FILES.previewOf(viewing.filename)} onerror={() => viewing && (noThumb[viewing.id] = true)} />
			{:else}
				<p class="no-preview"><Icon name={iconOf(viewing)} size={40} /><span>{FILES.noPreview}</span></p>
			{/if}
			<dl>
				<div><dt>{FILES.type}</dt><dd>{typeName(viewing.content_type)}</dd></div>
				<div><dt>{FILES.size}</dt><dd>{bytes(viewing.size_bytes ?? 0)}</dd></div>
				<div><dt>{FILES.created}</dt><dd>{jalali(viewing.created_at)}</dd></div>
				<div><dt>{FILES.owner}</dt><dd>{ownerOf(viewing)}</dd></div>
				{#if viewing.kind === 'media'}<div><dt>{FILES.media}</dt><dd>{FILES.mediaHint}</dd></div>{/if}
				{#if viewing.expires_at}<div><dt>{FILES.expires}</dt><dd>{jalali(viewing.expires_at)}</dd></div>{/if}
			</dl>
		</div>
	{/if}
	{#snippet actions()}
		{#if viewing}
			{@const v = viewing}
			<Button variant="danger" onclick={() => askDelete(v)}>{FILES.delete}</Button>
			{#if said(v.id)}<Button onclick={() => describe(v.id)}>{ASSETS.describe}</Button>{/if}
			<Button onclick={() => openShare(v)}>{FILES.share}</Button>
			<Button variant="primary" loading={busy === v.id} onclick={() => download(v)}>{FILES.download}</Button>
		{/if}
	{/snippet}
</Dialog>

<Dialog bind:open={shareOpen} title={FILES.shareTitle} description={FILES.shareIntro}>
	<div class="form">
		<Select id="share-hours" label={FILES.shareHours} options={hourOptions} bind:value={hours} />
		<NumberField id="share-max" label={FILES.shareMax} hint={FILES.shareMaxHint} min={1} bind:value={maxDownloads} />
		{#if link}
			<p>{FILES.shareReady}</p>
			<p class="link" data-testid="share-link"><Ltr code text={link} /></p>
		{/if}
		{#if fileShares.length}
			<h3>{FILES.sharesTitle}</h3>
			<ul class="shares">
				{#each fileShares as s (s.id)}
					<li>
						<span>{FILES.expiresAt}: {jalali(s.expires_at)}</span>
						<span>{FILES.downloads(faDigits(s.downloads), s.max_downloads === null ? null : faDigits(s.max_downloads))}</span>
						{#if s.revoked}
							<Badge>{FILES.revoked}</Badge>
						{:else}
							<Button loading={busy === s.id} onclick={() => revoke(s)}>{FILES.revoke}</Button>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</div>
	{#snippet actions()}
		<Button onclick={() => (shareOpen = false)}>{FILES.cancel}</Button>
		{#if link}
			<Button variant="primary" icon="copy" onclick={copyLink}>{FILES.copy}</Button>
		{:else}
			<Button variant="primary" loading={busy === 'share'} onclick={makeShare}>{FILES.shareCreate}</Button>
		{/if}
	{/snippet}
</Dialog>

<Dialog bind:open={deleteOpen} title={FILES.deleteTitle} description={deleting ? FILES.deleteConfirm(deleting.filename) : ''}>
	{#snippet actions()}
		<Button onclick={() => (deleteOpen = false)}>{FILES.cancel}</Button>
		<Button variant="danger" loading={busy === deleting?.id} onclick={confirmDelete}>{FILES.delete}</Button>
	{/snippet}
</Dialog>

<Inspector bind:open={describeOpen} row={describing} name={describing?.data.title || describing?.data.filename || ''} {others} onsaved={changed} />

<style>
	.quota {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	meter {
		inline-size: min(100%, 16rem);
	}
	/* The menu button sits on the thumbnail's top corner, so the text below gets the full width. */
	.menu-wrap {
		position: absolute;
		inset-block-start: 0.375rem;
		inset-inline-end: 0.375rem;
	}
	.more {
		font-size: var(--font-size-lg);
		line-height: 1;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		box-shadow: var(--shadow-overlay);
	}
	.more:hover {
		background: var(--color-surface-hover);
	}
	.menu {
		position: absolute;
		inset-block-start: calc(100% + 0.25rem);
		inset-inline-end: 0;
		z-index: 5;
		min-inline-size: 10rem;
		margin: 0;
		padding: 0.25rem;
		list-style: none;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-overlay);
	}
	.menu button {
		display: block;
		inline-size: 100%;
		min-block-size: var(--size-touch);
		padding: 0 0.75rem;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: inherit;
		font: inherit;
		text-align: start;
		cursor: pointer;
	}
	.menu button:hover,
	.menu button:focus-visible {
		background: var(--color-surface-hover);
	}
	.menu button:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.menu .danger {
		color: var(--color-state-danger);
	}
	.view {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.large {
		display: block;
		max-inline-size: 100%;
		max-block-size: 60vh;
		margin-inline: auto;
		border-radius: var(--radius-control);
		object-fit: contain;
	}
	.no-preview {
		display: flex;
		align-items: center;
		gap: var(--space-gap-inline);
		margin: 0;
		color: var(--color-text-muted);
	}
	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.25rem var(--space-gap-inline);
		margin: 0;
		font-size: var(--font-size-sm);
	}
	dl div {
		display: contents;
	}
	dt {
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	.form {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	.link {
		overflow-wrap: anywhere;
	}
	.shares {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		font-size: var(--font-size-sm);
	}
	.shares li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	h3 {
		margin: 0;
		font-size: var(--font-size-sm);
	}
</style>
