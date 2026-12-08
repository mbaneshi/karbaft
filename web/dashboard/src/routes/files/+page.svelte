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
		Ltr,
		NumberField,
		PageHeader,
		Select,
		Skeleton,
		toasts
	} from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { FILES, bytes } from '$lib/messages/files';
	import { problemMessage } from '$lib/messages';

	/** Files of the site and its users (#90): upload, download, share, delete. */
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

	const hourOptions = Object.entries(FILES.hours).map(([value, label]) => ({ value, label }));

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
	{#if items.length === 0}
		<div data-testid="empty"><EmptyState title={FILES.empty} text={FILES.emptyText} icon="folder" /></div>
	{:else}
		<ul class="files">
			{#each items as f (f.id)}
				<li class="card" aria-labelledby="file-{f.id}">
					<div class="head">
						<span class="name" id="file-{f.id}"><bdi>{f.filename}</bdi></span>
						{#if f.kind === 'media'}<Badge tone="info">{FILES.media}</Badge>{/if}
					</div>
					<dl>
						<div><dt>{FILES.size}</dt><dd>{bytes(f.size_bytes ?? 0)}</dd></div>
						<div><dt>{FILES.type}</dt><dd><Ltr code text={f.content_type} /></dd></div>
						<div><dt>{FILES.owner}</dt><dd>{f.subject_id === 'site' ? FILES.siteOwner : f.subject_id}</dd></div>
						<div><dt>{FILES.created}</dt><dd>{jalali(f.created_at)}</dd></div>
						{#if f.expires_at}<div><dt>{FILES.expires}</dt><dd>{jalali(f.expires_at)}</dd></div>{/if}
					</dl>
					<div class="actions">
						<Button loading={busy === f.id} onclick={() => download(f)}>{FILES.download}</Button>
						<Button onclick={() => openShare(f)}>{FILES.share}</Button>
						<Button variant="danger" onclick={() => ((deleting = f), (deleteOpen = true))}>{FILES.delete}</Button>
					</div>
				</li>
			{/each}
		</ul>
		{#if next}<Button onclick={() => load(true)}>{FILES.more}</Button>{/if}
	{/if}
{/if}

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
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		font-weight: 600;
	}
	.name {
		overflow-wrap: anywhere;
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
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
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
