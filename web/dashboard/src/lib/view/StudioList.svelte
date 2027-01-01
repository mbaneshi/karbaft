<script lang="ts">
	import { onDestroy } from 'svelte';
	import { whileHere } from '$lib/whileHere';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Link from '$lib/components/Link.svelte';
	import Select from '$lib/components/Select.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import { tipStarter } from '../../routes/studio/data';
	import { STUDIO } from '../../routes/studio/messages';
	import { useScreen } from './screenState.svelte';

	/** A whole piece: the heading is the document's (`lib/screens/studio-list.json`). */
	let {
		modulesOf = modules,
		entities = listEntities,
		insert = createEntity,
		closed = $bindable(false)
	}: { modulesOf?: typeof modules; entities?: typeof listEntities; insert?: typeof createEntity; closed?: boolean } = $props();

	/** Every carousel of the site, newest change first, and the way to start one. */
	const TYPE = 'studio_composition';
	const go = whileHere();
	let rows = $state<EntityRow[] | null>(null);
	let off = $state(false);
	let failure = $state('');
	let attempt = $state(0);
	let creating = $state(false);
	let name = $state('');
	let nameError = $state('');
	let busy = $state(false);
	let template = $state('blank');
	let size = $state('post');

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		try {
			const mods = await modulesOf();
			if (!mods.some((m) => m.enabled && m.entities.some((e) => e.type === TYPE))) {
				off = true;
				return;
			}
			rows = (await entities(TYPE, { sort: 'updated_at', desc: true, limit: 100 })).items;
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});
	$effect(() => {
		closed = off;
	});

	async function create(e: SubmitEvent) {
		e.preventDefault();
		if (!name.trim()) return;
		busy = true;
		nameError = '';
		try {
			const document = template === 'tip' ? (await tipStarter(size === 'story')).document : undefined;
			const { id } = await insert(TYPE, { title: name.trim(), ...(document ? { document } : {}) });
			await go(`${base}/studio/${id}`);
		} catch (err) {
			nameError = `${STUDIO.createFailed} ${message(err)}`;
		} finally {
			busy = false;
		}
	}

	/** Opens the window of a new one: the head's button (a document's `asks: "new"`, the hand page's own). */
	export const startNew = () => ((name = ''), (nameError = ''), (creating = true));

	const screen = useScreen();
	const answer = {
		run: startNew,
		busy: false,
		get off() {
			return off;
		}
	};
	screen.answers.set('new', answer);
	// The head's button stood back until there was something to answer it.
	screen.held = false;
	onDestroy(() => {
		if (screen.answers.get('new') === answer) screen.answers.delete('new');
	});
</script>

{#if off}
	<p class="note">{STUDIO.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !rows}
	<Skeleton lines={5} />
{:else if rows.length === 0}
	<EmptyState title={STUDIO.none} text={STUDIO.noneText} icon="images" />
{:else}
	<ul class="list" data-testid="carousels">
		{#each rows as r (r.id)}
			<li class="row">
				<Link href="{base}/studio/{r.id}"><span dir="auto">{String(r.data.title ?? '')}</span></Link>
				<span class="when">{jalali(r.updated_at)}</span>
			</li>
		{/each}
	</ul>
{/if}

<Dialog bind:open={creating} title={STUDIO.newCarousel}>
	<form id="studio-new" onsubmit={create}>
		<TextField id="studio-name" label={STUDIO.name} hint={STUDIO.nameHint} bind:value={name} error={nameError} required maxlength={200} dir="auto" />
		<Select id="studio-template" label={STUDIO.template} hint={template === 'tip' ? STUDIO.tipHint : undefined} options={[{ value: 'blank', label: STUDIO.blank }, { value: 'tip', label: STUDIO.tip }]} bind:value={template} />
		{#if template === 'tip'}
			<Select id="studio-size" label={STUDIO.size} options={[{ value: 'post', label: STUDIO.post }, { value: 'story', label: STUDIO.story }]} bind:value={size} />
		{/if}
	</form>
	{#snippet actions()}
		<Button onclick={() => (creating = false)}>{STUDIO.cancel}</Button>
		<Button variant="primary" type="submit" form="studio-new" loading={busy}>{STUDIO.create}</Button>
	{/snippet}
</Dialog>

<style>
	form {
		display: grid;
		gap: var(--space-gap-stack);
	}
	.note,
	.when {
		color: var(--color-text-muted);
	}
	.list {
		display: grid;
		gap: var(--space-gap-stack);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
</style>
