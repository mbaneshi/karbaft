<script lang="ts">
	import { searchAssets, type Summary } from '$lib/api/assets';
	import Button from '$lib/components/Button.svelte';
	import Checkbox from '$lib/components/Checkbox.svelte';
	import Select from '$lib/components/Select.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { listFiles, uploadFile, type StoredFile } from '$lib/api/storage';
	import { ASSETS } from '$lib/messages/assets';
	import { UI } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';

	/**
	 * An image of the site (`x-widget: image`): picked from the site's media
	 * (Files) or uploaded here; the value is the site-relative `/media/<id>`
	 * the public pages serve. A typed address stays possible. Only the site's
	 * own media is listed, never end users' files.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string } = $props();

	let open = $state(false);
	let items = $state<StoredFile[] | null>(null);
	let failure = $state('');
	let busy = $state(false);
	let input: HTMLInputElement | undefined = $state();

	// What the library says of each picture. Someone without the right to it,
	// or a site without the module, picks by picture and file name as before.
	let said = $state<Record<string, Summary>>({});
	let tag = $state('');
	let archived = $state(false);

	const tagsOf = (s?: Summary) => (s?.tags ?? '').split(/[,،]/).map((t) => t.trim()).filter(Boolean);
	const tags = $derived([...new Set((items ?? []).flatMap((f) => tagsOf(said[f.id])))].sort());
	const hasArchived = $derived((items ?? []).some((f) => said[f.id]?.archived));
	const shown = $derived(
		(items ?? []).filter((f) => (archived || !said[f.id]?.archived) && (!tag || tagsOf(said[f.id]).includes(tag)))
	);
	const name = (f: StoredFile) => said[f.id]?.title || said[f.id]?.alt || f.filename;

	async function describe() {
		try {
			const [live, old] = await Promise.all([searchAssets('', {}, 200), searchAssets('', { archived: true }, 200)]);
			said = Object.fromEntries([...live, ...old].map((s) => [s.object_id, s]));
		} catch {
			said = {};
		}
	}

	const src = (f: StoredFile) => `/media/${encodeURIComponent(f.id)}`;
	/** Previewed only when it is on this site: the dashboard loads nothing from elsewhere. */
	const local = $derived(typeof value === 'string' && value.startsWith('/') ? value : '');

	/**
	 * Whether the site serves `value` publicly. Only a `/media/<id>` of a site
	 * `media` object with variants does; an ordinary file 404s there and the
	 * public page would show only the alt text (#460). `null` = unknown/ok.
	 */
	let unresolved = $state(false);
	$effect(() => {
		const v = value;
		unresolved = false;
		if (typeof v !== 'string' || !v.startsWith('/media/')) return;
		let live = true;
		// `manual`: a good image answers with a redirect to the blob, which we need not follow.
		fetch(`${v.split('?')[0]}?w=64`, { method: 'GET', redirect: 'manual', credentials: 'same-origin' })
			.then((r) => {
				if (live && r.status === 404) unresolved = true;
			})
			.catch(() => {});
		return () => (live = false);
	});

	async function load() {
		failure = '';
		try {
			const res = await listFiles(undefined, 100);
			items = res.items.filter((f) => f.kind === 'media' && f.state === 'ready' && f.subject_id === 'site');
		} catch {
			items = [];
			failure = UI.imageLoadFailed;
		}
	}
	function show() {
		open = true;
		void load();
		void describe();
	}
	function pick(f: StoredFile) {
		value = src(f);
		open = false;
	}
	async function upload(e: Event) {
		const file = (e.currentTarget as HTMLInputElement).files?.[0];
		if (!file) return;
		busy = true;
		failure = '';
		try {
			const f = await uploadFile(file, undefined, undefined, 'media');
			value = src(f);
			open = false;
		} catch {
			failure = UI.imageUploadFailed;
		} finally {
			busy = false;
			if (input) input.value = '';
		}
	}
</script>

<div class="image" role="group" aria-labelledby="{id}-l">
	<span id="{id}-l" class="label">{label}</span>
	<div class="row">
		{#if local}<img class="thumb" src="{local}?w=320" alt="" />{/if}
		<Button icon="images" onclick={show}>{UI.pickImage}</Button>
		{#if value}<Button variant="quiet" icon="trash" onclick={() => (value = '')}>{UI.removeImage}</Button>{/if}
	</div>
	<TextField {id} label={UI.imageAddress} bind:value error={error ?? (unresolved ? UI.imageNotPublic : undefined)} maxlength={field.maxLength} dir="ltr" />
</div>

<Dialog bind:open title={UI.imageDialog} description={UI.imageDialogHint}>
	<input bind:this={input} type="file" accept="image/*" class="kit-visually-hidden" tabindex="-1" onchange={upload} />
	<div class="upload">
		<Button variant="primary" icon="plus" loading={busy} onclick={() => input?.click()}>{UI.uploadImage}</Button>
	</div>
	{#if failure}<p class="err" role="alert">{failure}</p>{/if}
	{#if items === null}
		<p class="muted" role="status">{UI.uploading}</p>
	{:else if items.length === 0}
		<p class="muted">{UI.noImages}</p>
	{:else}
		{#if tags.length || hasArchived}
			<div class="filters">
				{#if tags.length}
					<Select id="{id}-tag" label={ASSETS.tagFilter} options={[{ value: '', label: ASSETS.any }, ...tags.map((t) => ({ value: t, label: t }))]} bind:value={tag} />
				{/if}
				{#if hasArchived}<Checkbox id="{id}-archived" label={ASSETS.showArchived} bind:checked={archived} />{/if}
			</div>
		{/if}
		<ul class="grid">
			{#each shown as f (f.id)}
				<li>
					<button type="button" class="pick" aria-label={name(f)} aria-pressed={value === src(f)} onclick={() => pick(f)}>
						<img src="{src(f)}?w=320" alt="" loading="lazy" />
						<span class="name"><bdi>{name(f)}</bdi></span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</Dialog>

<style>
	.image {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		min-inline-size: 0;
	}
	.label {
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.thumb {
		inline-size: 4rem;
		block-size: 4rem;
		object-fit: cover;
		border-radius: var(--radius-control);
		border: 1px solid var(--color-border-default);
	}
	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-inline);
	}
	.upload {
		margin-block-end: var(--space-gap-inline);
	}
	.grid {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(7rem, 1fr));
		gap: 0.5rem;
	}
	.pick {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		inline-size: 100%;
		padding: 0.25rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		font: inherit;
		cursor: pointer;
	}
	.pick[aria-pressed='true'] {
		border-color: var(--color-surface-inverse);
		box-shadow: inset 0 0 0 1px var(--color-surface-inverse);
	}
	.pick:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.pick img {
		inline-size: 100%;
		aspect-ratio: 4 / 3;
		object-fit: cover;
		border-radius: var(--radius-control);
	}
	.name {
		font-size: var(--font-size-sm);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.muted {
		color: var(--color-text-muted);
	}
	.err {
		margin: 0 0 var(--space-gap-inline);
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
