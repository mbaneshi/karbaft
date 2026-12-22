<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { toasts } from '$lib/components';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { savePiece } from '$lib/api/compositions';
	import { problemMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import type { Doc } from '$lib/pageOps';
	import { newPieceType, toTemplate } from './pieces';

	/**
	 * «ذخیره به‌عنوان الگوی صفحه» (UI primitives stage 5c-2, decision P16): the
	 * page as it stands in the form becomes a page template, from which «صفحهٔ
	 * تازه از الگو» makes independent copies.
	 */
	let { doc, onsaved }: { doc: () => Doc; onsaved?: () => void } = $props();

	let open = $state(false);
	let name = $state('');
	let failure = $state('');
	let busy = $state(false);

	async function save() {
		busy = true;
		failure = '';
		try {
			await savePiece(toTemplate(doc(), { type: newPieceType(), label: name.trim(), hint: '' }), 0);
			open = false;
			name = '';
			toasts.show(UI.templateSaved, 'success');
			onsaved?.();
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<Button variant="quiet" onclick={() => (open = true)}>{UI.saveAsTemplate}</Button>
<Dialog bind:open title={UI.saveAsTemplate} description={UI.saveAsTemplateHint}>
	<TextField id="save-template-name" label={UI.templateName} bind:value={name} required />
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	{#snippet actions()}
		<Button variant="primary" disabled={busy || !name.trim()} onclick={save}>{UI.saveAsTemplate}</Button>
		<Button variant="quiet" onclick={() => (open = false)}>{UI.cancel}</Button>
	{/snippet}
</Dialog>

<style>
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
