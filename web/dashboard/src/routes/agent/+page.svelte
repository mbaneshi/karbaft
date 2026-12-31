<script lang="ts">
	import { onMount } from 'svelte';
	import { base } from '$app/paths';
	import { me } from '$lib/api/auth';
	import { siteInfo } from '$lib/api/site';
	import { typedOperator } from '$lib/operatorName';
	import { inbox, type InboxItem } from '$lib/api/inbox';
	import type { EntityInfo } from '$lib/types';
	import { modules } from '$lib/api/modules';
	import { allowed } from '$lib/menu';
	import { changesets, changeset as getChangeset, previewUrl } from '$lib/api/agent';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { Button, ErrorPanel, Link, PageHeader, Sheet, Skeleton } from '$lib/components';
	import Conversation from '$lib/components/patterns/Conversation.svelte';
	import { AGENT, assistantOff } from '$lib/messages/agent';
	import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
	import { problemMessage } from '$lib/messages';
	import type { ChangesetView } from '$lib/types';
	import ProposalPreview from '../e/[type]/[id]/ProposalPreview.svelte';
	import { INBOX_LIMIT, offNames, previewOf } from '../inbox/logic';
	import { INBOX } from '../inbox/messages';
	import PastConversations from './PastConversations.svelte';
	import RecordProposal from './RecordProposal.svelte';

	/**
	 * The assistant on the kit: heading and explanation, and the conversation
	 * pattern (kept per browser session and restored from the API). A proposed
	 * change stands under the reply that made it, with the page as it would
	 * become beside the conversation (wide) or in a sheet (narrow). A pending
	 * changeset no reply here made is listed above the conversation. This screen can draw a view under
	 * a reply, so its turns ask for views.
	 */
	let cards = $state<ChangesetView[]>([]);
	let failure = $state('');
	let busy = $state(false);
	let count = $state(0);
	/** Whether the assistant answers here; `null` until the site says. An unanswered question counts as yes. */
	let on = $state<boolean | null>(null);
	/** Where it does not: may this person switch things on, and who runs the site. */
	let owner = $state(false);
	let operator = $state('');
	let chat = $state<ReturnType<typeof Conversation>>();

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	function addCard(c: ChangesetView) {
		if (!cards.some((x) => x.id === c.id)) cards = [...cards, c];
	}

	/** Changeset ids drawn under a reply; the rest of the cards stand above. */
	let placed = $state<string[]>([]);
	const above = $derived(cards.filter((c) => !placed.includes(c.id)));
	const card = (id: string) => cards.find((c) => c.id === id);

	// One decided since it was proposed is not in the pending list: read it, so
	// its place says what became of it.
	const asked = new Set<string>();
	$effect(() => {
		for (const id of placed) {
			if (card(id) || asked.has(id)) continue;
			asked.add(id);
			getChangeset(id).then(addCard, (e) => (failure = message(e)));
		}
	});

	function decided(id: string, status: string) {
		cards = cards.map((c) => (c.id === id ? { ...c, status: status as ChangesetView['status'] } : c));
		if (sheet === id) sheet = null;
	}

	/** Records proposed in this conversation, as the inbox lists them; `null`: not waiting there. */
	let placedRecords = $state<string[]>([]);
	let filed = $state<Record<string, InboxItem | null>>({});
	let types = $state<Record<string, { label: string; titleField: string; fields: Record<string, string>; info: EntityInfo }>>({});
	let mayRead = $state(true);
	/** Modules that are off, and their record types. */
	let off = $state<Set<string>>(new Set());
	let perms = $state<string[]>([]);
	/** The inbox lists oldest first and stops at its limit: when it is full, a new proposal can be outside it. */
	let listFull = $state(false);
	const sought = new Set<string>();
	$effect(() => {
		const fresh = placedRecords.filter((id) => !sought.has(id));
		if (!fresh.length) return;
		for (const id of fresh) sought.add(id);
		void findRecords(fresh);
	});

	async function findRecords(ids: string[]) {
		try {
			const [view, mods, user] = await Promise.all([inbox(), modules().catch(() => []), me().catch(() => null)]);
			perms = user?.perms ?? [];
			mayRead = !user || allowed(user.perms, 'proposal:read');
			off = offNames(mods);
			for (const m of mods.filter((m) => m.enabled)) {
				for (const e of m.entities) {
					const fields: Record<string, string> = {};
					for (const [name, s] of Object.entries(e.schema?.properties ?? {})) {
						const label = (s as Record<string, unknown>)['x-label'];
						if (typeof label === 'string') fields[name] = label;
					}
					types[e.type] = { label: e.label, titleField: e.title_field, fields, info: e };
				}
			}
			// A source that did not answer says nothing about what is waiting.
			if (view.failed.includes('proposal')) {
				failure = INBOX.partial;
				return;
			}
			listFull = view.items.length >= INBOX_LIMIT;
			for (const id of ids) filed[id] = view.items.find((i) => i.source === 'proposal' && i.id === id) ?? null;
		} catch (e) {
			failure = message(e);
			for (const id of ids) sought.delete(id);
		}
	}

	const typeOf = (i: InboxItem) => {
		const p = previewOf(i);
		return p.kind === 'changes' ? types[p.type] : undefined;
	};

	/** The earlier conversations' sheet. */
	let past = $state(false);
	let current = $state<string | null>(null);
	async function pick(id: string) {
		past = false;
		await chat?.open(id);
	}

	const media = typeof matchMedia === 'function' ? matchMedia('(min-width: 64rem)') : null;
	let wide = $state(media?.matches ?? false);
	$effect(() => {
		const on = (e: MediaQueryListEvent) => (wide = e.matches);
		media?.addEventListener('change', on);
		return () => media?.removeEventListener('change', on);
	});

	const pageOf = (c: ChangesetView | undefined) => (c?.status === 'proposed' ? c.changes[0]?.page_id : undefined);
	/** Wide: the newest proposal of this conversation that changes a page and is still open. */
	const beside = $derived(wide ? placed.map(card).findLast((c) => pageOf(c)) : undefined);
	/** Narrow: the proposal whose preview is open in the sheet. */
	let sheet = $state<string | null>(null);
	const inSheet = $derived(sheet ? card(sheet) : undefined);
	// One wish, one control: where the screen draws the preview, the card does
	// not offer it again. A proposal of several pages keeps the card's links,
	// since the drawn preview shows one.
	const shown = (c: ChangesetView) => !!pageOf(c) && c.changes.length === 1 && (!wide || beside?.id === c.id);

	async function readState() {
		const info = await siteInfo().catch(() => null);
		if (info?.assistant !== false) return void (on = true);
		const user = await me().catch(() => null);
		owner = !!user && allowed(user.perms, 'settings:write');
		operator = typedOperator(info.operator_name);
		on = false;
	}

	onMount(async () => {
		void readState();
		try {
			for (const c of await changesets('proposed')) addCard(c);
		} catch (e) {
			failure = message(e);
		}
	});
</script>

<PageHeader
	title={AGENT.nav}
	description={on ? AGENT.intro : undefined}
	noGuide={!on}
	foldGuide={count > 0}
>
	{#snippet actions()}
		<Button onclick={() => (past = true)} disabled={busy}>{AGENT.past}</Button>
		{#if on && count}<Button icon="plus" onclick={() => chat?.startOver()} disabled={busy}>{AGENT.newConversation}</Button>{/if}
	{/snippet}
</PageHeader>

<div class="layout" class:split={!!beside}>
	<div class="agent">
		{#if above.length}
			<section class="pending" aria-labelledby="agent-pending">
				<h2 id="agent-pending">{AGENT.pending}</h2>
				<p class="hint">{AGENT.pendingIntro}</p>
				{#each above as c (c.id)}
					<ChangesetCard changeset={c} ondecided={(s) => decided(c.id, s)} />
				{/each}
			</section>
		{/if}
		{#if failure}<ErrorPanel message={failure} />{/if}
		{#if on === false}
			<p class="off">{assistantOff(owner, operator)}</p>
			{#if owner}<p><Link href="{base}/settings/ai">{PAGE_CONVERSATION.aiSettings}</Link></p>{/if}
		{/if}

		{#if on === null}<Skeleton />{:else}
		<Conversation
			readonly={!on}
			bind:this={chat}
			bind:busy
			bind:count
			bind:placed
			bind:placedRecords
			bind:current
			views
			storageKey="agent.conversation"
			onproposal={async (id) => addCard(await getChangeset(id))}
		>
			{#snippet under(id)}
				{@const c = card(id)}
				{#if c}
					<ChangesetCard
						changeset={c}
						previewLink={!shown(c)}
						onpreview={!wide && pageOf(c) ? () => (sheet = id) : undefined}
						ondecided={(s) => decided(id, s)}
					/>
				{/if}
			{/snippet}
			{#snippet records(ids)}
				{#each ids as id (id)}
					{@const item = filed[id]}
					{#if item}
						{@const type = typeOf(item)}
						<RecordProposal {item} kind={type?.label} labels={type?.fields} titleField={type?.titleField} info={type?.info} mayWrite={!!type && allowed(perms, `${type.info.type}:write`)} {off} />
					{:else if item === null}
						<p class="hint">
							{#if mayRead}{listFull ? AGENT.notShown : AGENT.notWaiting} <Link href="{base}/inbox">{INBOX.title}</Link>{:else}{AGENT.whoApproves}{/if}
						</p>
					{/if}
				{/each}
			{/snippet}
		</Conversation>
		{/if}
	</div>
	{#if beside}
		<aside class="beside">
			<ProposalPreview changeset={beside} pageId={pageOf(beside)!} ondecided={(s) => decided(beside.id, s)} />
		</aside>
	{/if}
</div>

<Sheet bind:open={past} title={AGENT.past}>
	{#if past}<PastConversations {current} {busy} onpick={pick} />{/if}
</Sheet>

{#if !wide && inSheet && pageOf(inSheet)}
	<Sheet bind:open={() => true, (v) => !v && (sheet = null)} title={PAGE_CONVERSATION.proposal}>
		<ProposalPreview changeset={inSheet} pageId={pageOf(inSheet)!} ondecided={(s) => decided(inSheet.id, s)} />
		<p class="tab"><Link href={previewUrl(inSheet.id, pageOf(inSheet)!)} external>{AGENT.previewTab}</Link></p>
	</Sheet>
{/if}

<style>
	.agent {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-section);
		max-inline-size: var(--size-measure-wide);
		min-inline-size: 0;
	}
	.off,
	.off + p {
		margin: 0;
	}
	.tab {
		margin: var(--space-gap-stack) 0 0;
		font-size: var(--font-size-sm);
	}
	.layout.split {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: var(--space-gap-section);
		align-items: start;
	}
	:global(main:has(.layout.split)) {
		max-inline-size: none;
	}
	.beside {
		position: sticky;
		inset-block-start: var(--space-gap-section);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.hint {
		margin: 0.25rem 0 var(--space-gap-stack);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
