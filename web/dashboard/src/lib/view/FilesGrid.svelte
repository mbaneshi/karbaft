<script lang="ts">
	import { onDestroy } from 'svelte';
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
	import Badge from '$lib/components/Badge.svelte';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Ltr from '$lib/components/Ltr.svelte';
	import NumberField from '$lib/components/NumberField.svelte';
	import Select from '$lib/components/Select.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { toasts } from '$lib/components/toast.svelte';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { FILES, PREVIEWABLE, bytes, typeName } from '$lib/messages/files';
	import { problemMessage } from '$lib/messages';
	import { ofSite } from '../../routes/files/owner';
	import { useScreen } from './screenState.svelte';

	/**
	 * Files of the site and its users (#90): a grid of thumbnails (images)
	 * or type icons; a click opens a larger preview with the details; the
	 * actions (download, share link, delete) sit in each tile's small menu.
	 * The page's head, with its upload button, is the frame's: that button
	 * calls `pick` (a document's `asks: "upload"`, the hand page's own).
	 */
	let { busy: uploading = $bindable(false) }: { busy?: boolean } = $props();

	/** Opens the file chooser; only ever called inside a click, or the browser refuses. */
	export const pick = () => input?.click();

	const screen = useScreen();
	const answer = {
		run: pick,
		get busy() {
			return progress !== null;
		}
	};
	screen.answers.set('upload', answer);
	// The head's button stood back until there was something to answer it.
	screen.held = false;
	onDestroy(() => {
		if (screen.answers.get('upload') === answer) screen.answers.delete('upload');
	});
	$effect(() => {
		uploading = progress !== null;
	});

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

	const hourOptions = Object.entries(FILES.hours).map(([value, label]) => ({ value, label }));
	const day = new Intl.DateTimeFormat('fa-IR-u-ca-persian', { dateStyle: 'medium' });

	/** The owner's preview of an image: a redirect to its closest smaller size. */
	const previewSrc = (f: StoredFile, w: number) => `/v1/storage/files/${encodeURIComponent(f.id)}/preview?w=${w}`;
	const hasPreview = (f: StoredFile) => PREVIEWABLE.includes(f.content_type) && !noThumb[f.id];
	const iconOf = (f: StoredFile) => (f.content_type.startsWith('image/') ? 'image' : f.content_type.startsWith('text/') || f.content_type === 'application/pdf' ? 'article' : 'file');
	const ofChat = (f: StoredFile) => f.subject_id.startsWith('chat:');
	const ownerOf = (f: StoredFile) => (ofSite(f) ? FILES.siteOwner : ofChat(f) ? FILES.chatOwner : FILES.userOwner(f.subject_id));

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
	function toggleMenu(f: StoredFile) {
		menuFor = menuFor === f.id ? null : f.id;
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

<input bind:this={input} class="kit-visually-hidden" type="file" tabindex="-1" aria-hidden="true" onchange={onpick} data-testid="file-input" />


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
	{#if items.length === 0}
		<div data-testid="empty"><EmptyState title={FILES.empty} text={FILES.emptyText} icon="folder" /></div>
	{:else}
		<ul class="files">
			{#each items as f (f.id)}
				<li class="tile" aria-labelledby="file-{f.id}" data-file={f.id}>
					<button type="button" class="thumb" aria-label={FILES.previewOf(f.filename)} onclick={() => openView(f)}>
						{#if hasPreview(f)}
							<img src={previewSrc(f, 320)} alt="" loading="lazy" decoding="async" onerror={() => (noThumb[f.id] = true)} />
						{:else}
							<span class="type-icon"><Icon name={iconOf(f)} size={36} /></span>
						{/if}
					</button>
					<div class="info">
						<span class="name" id="file-{f.id}" title={f.filename} dir="auto">{f.filename}</span>
						<span class="meta">{typeName(f.content_type)} · {bytes(f.size_bytes ?? 0)}</span>
						<span class="meta">{day.format(new Date(f.created_at))}</span>
						{#if f.kind === 'media' || !ofSite(f) || f.expires_at}
							<span class="tags">
								{#if f.kind === 'media'}<span title={FILES.mediaHint}><Badge tone="info">{FILES.media}</Badge></span>{/if}
								{#if !ofSite(f)}<Badge>{ofChat(f) ? FILES.chatFile : FILES.userFile}</Badge>{/if}
								{#if f.expires_at}<span class="expiry">{FILES.expires}: {jalali(f.expires_at)}</span>{/if}
							</span>
						{/if}
					</div>
					<div class="menu-wrap">
						<button
							type="button"
							class="kit-icon-btn more"
							id="more-{f.id}"
							aria-label={FILES.actions(f.filename)}
							aria-expanded={menuFor === f.id}
							aria-controls="menu-{f.id}"
							onclick={() => toggleMenu(f)}><span aria-hidden="true">⋯</span></button
						>
						{#if menuFor === f.id}
							<ul class="menu" id="menu-{f.id}">
								<li><button type="button" onclick={() => openView(f)}>{FILES.preview}</button></li>
								<li><button type="button" disabled={busy === f.id} onclick={() => download(f)}>{FILES.download}</button></li>
								<li><button type="button" onclick={() => openShare(f)}>{FILES.share}</button></li>
								<li><button type="button" class="danger" onclick={() => askDelete(f)}>{FILES.delete}</button></li>
							</ul>
						{/if}
					</div>
				</li>
			{/each}
		</ul>
		{#if next}<Button onclick={() => load(true)}>{FILES.more}</Button>{/if}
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
	.files {
		list-style: none;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 12rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.tile {
		position: relative;
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		transition: border-color var(--motion-fast);
	}
	.tile:hover {
		border-color: var(--color-border-strong);
	}
	.thumb {
		display: grid;
		place-items: center;
		aspect-ratio: 4 / 3;
		inline-size: 100%;
		padding: 0;
		border: 0;
		border-start-start-radius: var(--radius-card);
		border-start-end-radius: var(--radius-card);
		border-block-end: 1px solid var(--color-border-default);
		background: var(--color-surface-sunken);
		overflow: hidden;
		cursor: zoom-in;
	}
	.thumb:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.thumb img {
		inline-size: 100%;
		block-size: 100%;
		object-fit: cover;
	}
	.type-icon {
		color: var(--color-text-muted);
	}
	.info {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		padding: 0.5rem 0.75rem 0.625rem;
		min-inline-size: 0;
		font-size: var(--font-size-sm);
	}
	.name {
		font-weight: 600;
		/* The dashboard is RTL; a Latin name keeps its own direction (truncated at its end) but sits on the right. */
		text-align: right;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.meta,
	.expiry {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.tags {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem;
		margin-block-start: 0.25rem;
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
	/* Two thumbnails per row on a phone; the details then wrap instead of being cut. */
	@media (max-width: 40rem) {
		.files {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: var(--space-gap-inline);
		}
		.meta {
			white-space: normal;
		}
	}
</style>
