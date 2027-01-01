<script lang="ts">
	import RecordPanel from '$lib/RecordPanel.svelte';
	import { useReadOnly } from '$lib/readOnly';
	import { goto } from '$app/navigation';
	import { whileHere } from '$lib/whileHere';
	import { base } from '$app/paths';
	import { getEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, EmptyState, ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import type { EntityInfo } from '$lib/types';
	import { shopInfo } from './data';
	import { hiddenBy } from './logic';
	import { SHOP } from './messages';
	import { RECORDS, ShopRules } from './rules.svelte';
	import Seen from './Seen.svelte';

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
	let version = $state(0);
	let failure = $state('');
	/** The form as it stands, for the line that says whether a buyer sees it. */
	let draft = $state<Record<string, unknown>>({});
	let panel = $state<ReturnType<typeof RecordPanel>>();
	const rules = new ShopRules(() => type);

	const readOnly = useReadOnly();
	const isNew = $derived(id === 'new');
	const go = whileHere();
	const listHref = $derived(`${base}${list}`);

	async function load() {
		failure = '';
		info = null;
		try {
			const found = (await shopInfo())?.[type] ?? null;
			if (!found) {
				off = true;
				return;
			}
			if (type === 'shop_product') await rules.loadCategories();
			if (isNew) {
				saved = { ...preset };
				version = 0;
			} else {
				const row = await getEntity(type, id);
				saved = row.data;
				version = row.version;
			}
			draft = saved;
			info = rules.worded(found);
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	async function onsaved(r: { id: string; version: number; data: Record<string, unknown> }) {
		if (isNew) {
			if (!oncreated) return rules.created(r, list, go);
			const unseen = type in RECORDS && hiddenBy(type, r.data, rules.published()).length > 0;
			toasts.show(unseen ? SHOP.seen.savedHidden : ENTITIES.created, unseen ? 'info' : 'success');
			return oncreated();
		}
		version = r.version;
		saved = r.data;
		toasts.show(ENTITIES.saved, 'success');
	}

	async function ondeleted() {
		toasts.show(ENTITIES.deleted, 'success');
		await go(listHref);
	}

	$effect(() => {
		if (info) onrow?.(saved);
	});

	$effect(() => {
		void type;
		void id;
		void load();
	});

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
{:else if !info}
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

	{#snippet seen()}
		<Seen {type} {rules} {draft} {saved} {isNew} save={(patch) => void panel?.saveWith(patch)} />
	{/snippet}
	<RecordPanel
		bind:this={panel}
		{type}
		{info}
		id={isNew ? undefined : id}
		{saved}
		{version}
		{title}
		{keep}
		prepare={(d) => rules.prepare(d, isNew ? undefined : saved)}
		folded={info.schema.properties?.slug ? ['slug'] : []}
		foldedLabel={SHOP.advanced}
		onchange={(d) => (draft = d)}
		{onsaved}
		{ondeleted}
		oncancel={() => goto(listHref)}
		onreload={load}
		above={seen}
	/>
{/if}
