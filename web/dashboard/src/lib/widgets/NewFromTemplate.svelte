<script lang="ts">
	import { whileHere } from '$lib/whileHere';
	import { base } from '$app/paths';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { listPieces } from '$lib/api/compositions';
	import { createEntity } from '$lib/api/entities';
	import { problemMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import { AGENT } from '$lib/messages/agent';
	import { nodeToDoc, templates, type Piece } from './pieces';

	/**
	 * «صفحهٔ تازه از الگو» (UI primitives stage 5c-2, decision P16): a new page
	 * whose doc is a copy of a page template's body; pieces inside it stay
	 * linked, the page itself is the owner's own. Shown only when the site has
	 * a template.
	 */
	const go = whileHere();
	let list = $state<Piece[]>([]);
	$effect(() => {
		listPieces().then(
			(rows) => (list = templates(rows ?? [])),
			() => (list = [])
		);
	});
	let open = $state(false);
	let chosen = $state('');
	let title = $state('');
	let slug = $state('');
	let failure = $state('');
	let busy = $state(false);

	async function create() {
		const t = list.find((p) => p.type === chosen);
		if (!t) return;
		busy = true;
		failure = '';
		try {
			const doc = nodeToDoc(t.variants[0].body);
			const out = await createEntity('page', { slug: slug.trim(), title: title.trim(), published: false, doc });
			open = false;
			await go(`${base}/e/page/${encodeURIComponent(out.id)}`);
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

{#if list.length}
	<Button onclick={() => ((chosen = list[0].type), (open = true))}>{UI.newFromTemplate}</Button>
	<Dialog bind:open title={UI.newFromTemplate} description={UI.newFromTemplateHint}>
		<div class="form">
			<fieldset>
				<legend>{UI.pickTemplate}</legend>
				{#each list as t (t.type)}
					<label class="choice"><input type="radio" name="template" value={t.type} bind:group={chosen} /><span dir="auto">{t.label}</span></label>
				{/each}
			</fieldset>
			<TextField id="template-title" label={UI.title} bind:value={title} required />
			<TextField id="template-slug" label={AGENT.fieldSlug} bind:value={slug} required dir="ltr" />
			{#if failure}<p class="error" role="alert">{failure}</p>{/if}
		</div>
		{#snippet actions()}
			<Button variant="primary" disabled={busy || !title.trim() || !slug.trim()} onclick={create}>{UI.createPage}</Button>
			<Button variant="quiet" onclick={() => (open = false)}>{UI.cancel}</Button>
		{/snippet}
	</Dialog>
{/if}

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: 0.35rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.choice {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		cursor: pointer;
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
