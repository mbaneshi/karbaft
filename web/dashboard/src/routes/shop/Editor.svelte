<script lang="ts">
	import RecordView from '$lib/RecordView.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { createEntity, deleteEntity, getEntity, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, Button, EmptyState, ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { EntityForm, type CommandRunner, type EntityDescription } from '$lib/components/patterns';
	import { problemMessage } from '$lib/messages';
	import { may } from '$lib/session.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import Revisions from '$lib/Revisions.svelte';
	import type { EntityInfo, EntityRow, Revision } from '$lib/types';
	import { listUpTo, shopInfo } from './data';
	import { freeName, hiddenBy, slugOf } from './logic';
	import { SHOP } from './messages';

	/**
	 * One shop record in its generated form: the EntityForm pattern over the
	 * type's own schema (the same form the generic record screen draws, photo
	 * upload and list ordering included), saved through the entity's commands,
	 * with the version history beside it. Only where it leads back to differs:
	 * the shop's own list.
	 */
	let {
		type,
		id,
		list,
		listLabel,
		heading,
		description,
		preset,
		keep = false,
		oncreated,
		onrow
	}: {
		type: string;
		id: string;
		list: string;
		listLabel: string;
		/** The page's title and line, for a row that has no name of its own. */
		heading?: string;
		description?: string;
		/** What a new row starts with: fields the form does not show. */
		preset?: Record<string, unknown>;
		/** The row is never deleted from here. */
		keep?: boolean;
		/** Instead of going back to the list after a new row is saved. */
		oncreated?: () => void;
		/** Told the row as it is stored, when read and after a save. */
		onrow?: (data: Record<string, unknown>) => void;
	} = $props();

	let info = $state<EntityInfo | null>(null);
	let off = $state(false);
	let saved = $state<Record<string, unknown>>({});
	let draftStart = $state<Record<string, unknown>>({});
	let version = $state(0);
	let failure = $state('');
	let history = $state<Revision[]>([]);
	let restored = $state(false);
	let formKey = $state(0);
	/** The form as it stands, for the line that says whether a buyer sees it. */
	let draft = $state<Record<string, unknown>>({});
	let form = $state<ReturnType<typeof EntityForm>>();
	/** Null until read, or when this person may not read categories. */
	let categories = $state<EntityRow[] | null>(null);

	/** Where one record of a type opens: the types a buyer can be shown. */
	const RECORDS: Record<string, string> = { shop_product: '/shop/products', shop_category: '/shop/categories', shop_delivery_method: '/shop/delivery' };

	const readOnly = useReadOnly();
	const isNew = $derived(id === 'new');
	const listHref = $derived(`${base}${list}`);

	async function load() {
		failure = '';
		restored = false;
		history = [];
		info = null;
		try {
			const found = (await shopInfo())?.[type] ?? null;
			if (!found) {
				off = true;
				return;
			}
			if (type === 'shop_product') await loadCategories();
			if (isNew) {
				saved = { ...preset };
				version = 0;
			} else {
				const row = await getEntity(type, id);
				saved = row.data;
				version = row.version;
				if (!readOnly()) void loadHistory();
			}
			draftStart = saved;
			draft = saved;
			formKey++;
			info = worded(found);
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	/** The fields an owner may leave empty say so. */
	function worded(found: EntityInfo): EntityInfo {
		const hints: Record<string, string> = { slug: SHOP.slugHint, code: SHOP.codeHint, category: SHOP.categoryHint };
		const properties = Object.fromEntries(
			Object.entries(found.schema.properties ?? {}).map(([name, f]) => [name, hints[name] ? { ...f, 'x-hint': hints[name] } : f])
		);
		return { ...found, schema: { ...found.schema, properties } };
	}

	async function loadCategories() {
		try {
			categories = (await listUpTo('shop_category')).items;
		} catch {
			categories = null;
		}
	}

	/** The category for a product whose owner chose none; made, published, the first time. */
	async function otherCategory(): Promise<string> {
		const found = (await listUpTo('shop_category')).items.find((r) => r.data.slug === 'other' || r.data.name === SHOP.otherCategory);
		if (found) return found.id;
		const made = await createEntity('shop_category', { name: SHOP.otherCategory, slug: 'other', position: 0, attributes: [], published: true });
		return String(made.id);
	}

	/** An address, a code and a category are made for who leaves them empty; one that exists stays. */
	async function prepare(data: Record<string, unknown>) {
		if (type !== 'shop_product' && type !== 'shop_category') return data;
		const out = { ...data };
		const product = type === 'shop_product';
		const rows = !out.slug || (product && !out.code) ? (await listUpTo(type)).items : [];
		const used = (field: string) => new Set(rows.map((r) => String(r.data[field] ?? '')));
		out.slug ||= (!isNew && saved.slug) || freeName(slugOf(out.name), product ? 'p' : 'c', used('slug'));
		if (product) {
			out.code ||= (!isNew && saved.code) || freeName('', 'K', used('code'));
			if (!out.category && out.name) {
				out.category = await otherCategory();
				await loadCategories();
			}
		}
		return out;
	}

	const published = $derived(categories && new Set(categories.filter((c) => c.data.published === true).map((c) => c.id)));
	const shownTo = $derived(type in RECORDS);
	const hidden = $derived(shownTo ? hiddenBy(type, draft, published) : []);
	const changed = $derived(isNew || hidden.join() !== hiddenBy(type, saved, published).join());
	const soldOut = $derived(type === 'shop_product' && !hidden.length && draft.in_stock !== true);
	const REASONS = { unpublished: SHOP.seen.unpublished, inactive: SHOP.seen.inactive, category: SHOP.seen.category };

	/** One tap: saves the form with the record's own switch on. */
	const show = () => void form?.saveWith(type === 'shop_delivery_method' ? { active: true } : { published: true });

	async function publishCategory() {
		const id = String(draft.category ?? '');
		try {
			const row = await getEntity('shop_category', id);
			await updateEntity('shop_category', id, { ...row.data, published: true }, row.version);
			await loadCategories();
			toasts.show(ENTITIES.saved, 'success');
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger');
		}
	}

	/** The history panel is a convenience: a failure here must not hide the form. */
	async function loadHistory() {
		try {
			history = (await fetchRevisions(type, id)) ?? [];
		} catch {
			history = [];
		}
	}

	$effect(() => {
		if (info) onrow?.(saved);
	});

	$effect(() => {
		void type;
		void id;
		void load();
	});

	const entity = $derived<EntityDescription | null>(
		info
			? { label: info.label, labelPlural: info.label_plural, columns: [], schema: info.schema, commands: may(`${type}:write`) ? { create: 'create', update: 'update', ...(keep ? {} : { delete: 'delete' }) } : {} }
			: null
	);

	/** The form's commands, through the entity's REST routes (which run the same commands on the server). */
	const run: CommandRunner = async (name, input) => {
		const i = input as { id?: string; data?: Record<string, unknown>; version?: number };
		if (name === 'create') return createEntity(type, i.data ?? {});
		if (name === 'update') return updateEntity(type, i.id!, i.data ?? {}, i.version!);
		await deleteEntity(type, i.id!, i.version!);
		return {};
	};

	async function onsaved(r: { id: string; version: number; data: Record<string, unknown> }) {
		if (isNew) {
			// One a buyer cannot see yet stays open, with the reason and the switch.
			const unseen = shownTo && hiddenBy(type, r.data, published).length > 0;
			toasts.show(unseen ? SHOP.seen.savedHidden : ENTITIES.created, unseen ? 'info' : 'success');
			if (oncreated) oncreated();
			else await goto(unseen ? `${base}${RECORDS[type]}/${encodeURIComponent(r.id)}` : listHref);
			return;
		}
		version = r.version;
		saved = r.data;
		restored = false;
		toasts.show(ENTITIES.saved, 'success');
		void loadHistory();
	}

	async function ondeleted() {
		toasts.show(ENTITIES.deleted, 'success');
		await goto(listHref);
	}

	/** Loads a revision into the form, unsaved; the version check still applies on save. */
	function restore(data: Record<string, unknown>) {
		draftStart = structuredClone($state.snapshot(data));
		restored = true;
		formKey++;
	}

	const title = $derived.by(() => {
		if (!info) return '';
		if (heading) return heading;
		if (isNew) return SHOP.newTitle[type] ?? ENTITIES.newTitle(info.label);
		const v = saved[info.title_field];
		return typeof v === 'string' && v ? v : info.label;
	});
	const hasPublished = $derived(info?.schema?.properties?.published?.type === 'boolean');
</script>

{#if off}
	<PageHeader title={listLabel} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader title={info?.label ?? listLabel} />
	<ErrorPanel message={failure} onretry={load} />
{:else if !info || !entity}
	<Skeleton lines={8} />
{:else}
	<PageHeader {title} description={description ?? (isNew ? undefined : info.label)}>
		{#snippet actions()}
			{#if hasPublished && !isNew}
				{#if saved.published === true}<Badge tone="success">{ENTITIES.published}</Badge>{:else}<Badge>{ENTITIES.draft}</Badge>{/if}
			{/if}
			<Link href={listHref}>{SHOP.back(listLabel)}</Link>
		{/snippet}
	</PageHeader>

	{#if readOnly()}
		{#if !isNew}<RecordView {info} data={saved} />{/if}
	{:else}
	<div class="layout">
		<section class="card">
			{#if shownTo}
				<div class="seen" class:off={hidden.length > 0 || soldOut} role="status">
					<p>
						{#if changed}{hidden.length ? SHOP.seen.willNo : SHOP.seen.willYes}{:else}{hidden.length ? SHOP.seen.no[type] : SHOP.seen.yes[type]}{/if}
						{#each hidden as why (why)}<span>{REASONS[why]}</span>{/each}
						{#if soldOut}<span>{SHOP.seen.outOfStock}</span>{/if}
					</p>
					{#if hidden.includes('unpublished') || hidden.includes('inactive')}
						<Button onclick={show}>{isNew ? SHOP.seen.saveShow : SHOP.seen.show}</Button>
					{/if}
					{#if hidden.includes('category')}<Button onclick={publishCategory}>{SHOP.seen.showCategory}</Button>{/if}
					{#if soldOut}<Button onclick={() => void form?.saveWith({ in_stock: true })}>{SHOP.seen.stock}</Button>{/if}
				</div>
			{/if}
			{#if restored}<p class="notice" role="status">{ENTITIES.restoredNotice}</p>{/if}
			{#key formKey}
				<EntityForm
					bind:this={form}
					{entity}
					{prepare}
					folded={info?.schema.properties?.slug ? ['slug'] : []}
					foldedLabel={SHOP.advanced}
					onchange={(d) => (draft = d)}
					id={isNew ? undefined : id}
					{version}
					value={draftStart}
					{title}
					{run}
					idPrefix=""
					{onsaved}
					{ondeleted}
					oncancel={() => goto(listHref)}
					onreload={load}
				/>
			{/key}
		</section>
		{#if !isNew && may(`${type}:write`)}<Revisions revisions={history} onrestore={restore} />{/if}
	</div>
	{/if}
{/if}

<style>
	.layout {
		display: grid;
		gap: var(--space-gap-section);
		grid-template-columns: minmax(0, 1fr);
		align-items: start;
	}
	@media (min-width: 64rem) {
		.layout {
			grid-template-columns: minmax(0, 1fr) 18rem;
		}
	}
	.card {
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	.seen {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-success);
		border-radius: var(--radius-card);
	}
	.seen.off {
		border-color: var(--color-state-warning);
	}
	.seen p {
		margin: 0;
	}
	.notice {
		margin: 0 0 var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-info);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
	}
</style>
