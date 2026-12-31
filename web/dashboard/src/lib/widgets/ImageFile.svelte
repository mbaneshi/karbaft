<script lang="ts">
	import { mediaUrl, uploadFile } from '$lib/api/storage';
	import { Problem } from '$lib/api';
	import Button from '$lib/components/Button.svelte';
	import { problemMessage } from '$lib/messages';
	import { SETTINGS } from '$lib/messages/settings';
	import type { FieldSchema } from '$lib/types';
	import { phrase } from '$lib/phrase';

	const T = SETTINGS.image;

	/**
	 * A site image (logo, tab icon): uploaded as site `media` through the
	 * files capability, kept as the stored file's id. The id is saved with
	 * the form; the public site serves it at `/media/{id}`.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(null),
		error
	}: { id: string; label: string; field: FieldSchema; value: string | null | undefined; error?: string } = $props();

	const ACCEPT = 'image/png,image/jpeg,image/webp,image/gif';
	let input = $state<HTMLInputElement>();
	let busy = $state(false);
	let failure = $state('');
	let changed = $state(false);

	async function pick(e: Event & { currentTarget: HTMLInputElement }) {
		const file = e.currentTarget.files?.[0];
		e.currentTarget.value = '';
		if (!file) return;
		busy = true;
		failure = '';
		try {
			const stored = await uploadFile(file, undefined, undefined, 'media');
			value = stored.id;
			changed = true;
		} catch (err) {
			failure = err instanceof Problem ? problemMessage(err) : T.failed;
		} finally {
			busy = false;
		}
	}

	function remove() {
		value = null;
		changed = true;
	}
</script>

<!-- A group, not a heading: a field label must not break the page's heading order. -->
<div class="image" role="group" aria-labelledby="{id}-l">
	<p class="label" id="{id}-l">{label}</p>
	{#if field['x-hint']}<p class="hint" id="{id}-hint">{field['x-hint']}</p>{/if}
	<div class="row">
		<span class="thumb" class:empty={!value}>
			{#if value}<img src={mediaUrl(value, 160)} alt={phrase(T.current, { label })} />{:else}<span>{T.none}</span>{/if}
		</span>
		<div class="actions">
			<input bind:this={input} id="{id}-file" aria-labelledby="{id}-l" type="file" accept={ACCEPT} class="kit-visually-hidden" tabindex="-1" onchange={pick} />
			<Button {id} loading={busy} icon="image" aria-describedby="{id}-hint" onclick={() => input?.click()}
				>{value ? T.replace : T.upload}</Button
			>
			{#if value}<Button variant="quiet" onclick={remove}>{T.remove}</Button>{/if}
		</div>
	</div>
	{#if changed}<p class="hint" aria-live="polite">{T.saveToApply}</p>{/if}
	{#if failure}<p class="err" role="alert">{failure}</p>{/if}
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.image {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
	p {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.label {
		font-weight: 700;
	}
	.hint {
		color: var(--color-text-muted);
	}
	.err {
		color: var(--color-state-danger);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.thumb {
		display: grid;
		place-items: center;
		inline-size: calc(var(--size-touch) * 1.5);
		block-size: calc(var(--size-touch) * 1.5);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		overflow: hidden;
	}
	.thumb.empty {
		border-style: dashed;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.thumb img {
		max-inline-size: 100%;
		max-block-size: 100%;
		object-fit: contain;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
