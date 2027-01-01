<script lang="ts">
	import { whileHere } from '$lib/whileHere';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { createEntity, listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { Button, Dialog, EmptyState, ErrorPanel, Link, PageHeader, Select, Skeleton, TextField } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityRow } from '$lib/types';
	import { tipStarter } from './data';
	import { STUDIO } from './messages';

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
			const mods = await modules();
			if (!mods.some((m) => m.enabled && m.entities.some((e) => e.type === TYPE))) {
				off = true;
				return;
			}
			rows = (await listEntities(TYPE, { sort: 'updated_at', desc: true, limit: 100 })).items;
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	async function create(e: SubmitEvent) {
		e.preventDefault();
		if (!name.trim()) return;
		busy = true;
		nameError = '';
		try {
			const document = template === 'tip' ? (await tipStarter(size === 'story')).document : undefined;
			const { id } = await createEntity(TYPE, { title: name.trim(), ...(document ? { document } : {}) });
			await go(`${base}/studio/${id}`);
		} catch (err) {
			nameError = `${STUDIO.createFailed} ${message(err)}`;
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={STUDIO.title} description={STUDIO.intro}>
	{#snippet actions()}
		<Button variant="primary" icon="plus" disabled={off} onclick={() => ((name = ''), (nameError = ''), (creating = true))}>{STUDIO.newCarousel}</Button>
	{/snippet}
</PageHeader>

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
