<script lang="ts">
	import { Problem } from '$lib/api';
	import { Skeleton } from '$lib/components';
	import { previewBlob } from './data';
	import { STUDIO } from './messages';

	/**
	 * One page as the server draws it: the same PNG the export stores. The
	 * last picture stays up while the next one is drawn, so typing does not
	 * make the page flash.
	 */
	let { id, page, version, ratio }: { id: string; page: number; version: number; ratio: string } = $props();

	let url = $state('');
	let error = $state('');

	$effect(() => {
		const stop = new AbortController();
		previewBlob(id, page, version, stop.signal).then(
			(blob) => {
				const next = URL.createObjectURL(blob);
				if (url) URL.revokeObjectURL(url);
				url = next;
				error = '';
			},
			(e) => {
				if (stop.signal.aborted) return;
				error = STUDIO.renderError(e instanceof Problem ? e.code : undefined);
			}
		);
		return () => stop.abort();
	});

	$effect(() => () => {
		if (url) URL.revokeObjectURL(url);
	});
</script>

<div class="preview" style:aspect-ratio={ratio} data-testid="preview-{page}">
	{#if error}
		<p class="error" role="alert">{error}</p>
	{:else if url}
		<img src={url} alt={STUDIO.previewOf(page + 1)} />
	{:else}
		<Skeleton lines={3} />
	{/if}
</div>

<style>
	.preview {
		display: grid;
		place-items: center;
		inline-size: 100%;
		overflow: hidden;
		background: var(--color-surface-sunken);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	img {
		display: block;
		inline-size: 100%;
		block-size: 100%;
		object-fit: contain;
	}
	.error {
		margin: 0;
		padding: var(--space-inset-card);
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
		text-align: center;
	}
</style>
