<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { Problem } from '$lib/api/core';
	import { listFiles, uploadFile, type StoredFile } from '$lib/api/storage';
	import { problemMessage } from '$lib/messages';
	import { bytes, typeName } from '$lib/messages/files';
	import { UI } from '$lib/messages/ui';
	import type { FieldSchema } from '$lib/types';

	/**
	 * A published file of the site (`x-widget: file`): a document, a video
	 * or a sound, picked from the site's published files or uploaded here.
	 * The value is the address of the site's public door, `/media/<id>/file`.
	 * Which types are accepted is the server's answer, not a list kept here:
	 * a refusal is shown in the server's own words (the message table).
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

	const src = (f: StoredFile) => `/media/${encodeURIComponent(f.id)}/file`;

	/** Whether the door knows `value`: a private or deleted file answers 404. */
	let unresolved = $state(false);
	$effect(() => {
		const v = value;
		unresolved = false;
		if (typeof v !== 'string' || !/^\/media\/[^/]+\/file$/.test(v)) return;
		let live = true;
		// `manual`: a published file answers with a redirect, which we need not follow.
		fetch(v, { method: 'GET', redirect: 'manual', credentials: 'same-origin' })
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
			items = res.items.filter(
				(f) => f.kind === 'media' && f.state === 'ready' && f.subject_id === 'site' && !f.content_type.startsWith('image/')
			);
		} catch {
			items = [];
			failure = UI.fileLoadFailed;
		}
	}
	function show() {
		open = true;
		void load();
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
		} catch (e) {
			failure = problemMessage(e instanceof Problem ? e : ({} as Problem));
		} finally {
			busy = false;
			if (input) input.value = '';
		}
	}
</script>

<div class="file" role="group" aria-labelledby="{id}-l">
	<span id="{id}-l" class="label">{label}</span>
	<div class="row">
		<Button icon="file" onclick={show}>{UI.pickFile}</Button>
		{#if value}<Button variant="quiet" icon="trash" onclick={() => (value = '')}>{UI.removeFile}</Button>{/if}
	</div>
	<TextField {id} label={UI.fileAddress} bind:value error={error ?? (unresolved ? UI.fileNotPublic : undefined)} maxlength={field.maxLength} dir="ltr" />
</div>

<Dialog bind:open title={UI.fileDialog} description={UI.fileDialogHint}>
	<p class="note">{UI.filePdfNote} {UI.filePublicNote}</p>
	<input bind:this={input} type="file" class="kit-visually-hidden" tabindex="-1" onchange={upload} />
	<div class="upload">
		<Button variant="primary" icon="plus" loading={busy} onclick={() => input?.click()}>{UI.uploadPublicFile}</Button>
	</div>
	{#if failure}<p class="err" role="alert">{failure}</p>{/if}
	{#if items === null}
		<p class="muted" role="status">{UI.uploading}</p>
	{:else if items.length === 0}
		<p class="muted">{UI.noPublicFiles}</p>
	{:else}
		<ul class="list">
			{#each items as f (f.id)}
				<li>
					<button type="button" class="pick" aria-label={f.filename} aria-pressed={value === src(f)} onclick={() => pick(f)}>
						<span class="name"><bdi>{f.filename}</bdi></span>
						<span class="muted">{typeName(f.content_type)}{f.size_bytes === null ? '' : `، ${bytes(f.size_bytes)}`}</span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</Dialog>

<style>
	.file {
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
	.note {
		margin: 0 0 var(--space-gap-inline);
		font-size: var(--font-size-sm);
	}
	.upload {
		margin-block-end: var(--space-gap-inline);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}
	.pick {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 0.25rem var(--space-gap-inline);
		inline-size: 100%;
		padding: 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		font: inherit;
		text-align: start;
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
	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.muted {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.err {
		margin: 0 0 var(--space-gap-inline);
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
