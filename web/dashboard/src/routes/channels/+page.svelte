<script lang="ts">
	import { Button, Dialog, ErrorLine, LoadState, PageHeader, Select, Tabs, TextField } from '$lib/components';
	import Badge from '$lib/components/Badge.svelte';
	import { MAX_BODY_CHARS, channelsSend, channelsThread, channelsThreads, type Channel, type Purpose, type ThreadItem, type ThreadMessage } from '$lib/api/channels';
	import { listEntities } from '$lib/api/entities';
	import { siteOverview, type SiteOverview } from '$lib/api/overview';
	import { jalali } from '$lib/jalali';
	import { CHANNELS } from '$lib/messages/channels';
	import type { EntityRow } from '$lib/types';
	import Thread from './Thread.svelte';
	import { mask, message, outcome, previewLine, tick } from './logic';

	/** Conversations: the list, one thread open, and the box to start a new one. */
	let threads = $state<ThreadItem[] | null>(null);
	let services = $state<SiteOverview['services'] | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	let tab = $state('threads');
	let open = $state('');
	let starting = $state(false);
	let q = $state('');
	/** Null until the search answers: no contact is called none before that. */
	let contacts = $state<EntityRow[] | null>(null);
	let unsearched = $state('');
	let chosen = $state('');
	let channel = $state<Channel>('sms');
	let purpose = $state<Purpose>('service');
	let body = $state('');
	let busy = $state(false);
	let note = $state('');
	let stageFilter = $state('');
	let log = $state<(ThreadMessage & { who: string })[] | null>(null);

	/** Bale waits for S5: a bot may only answer a chat the person started, and nothing is received yet. */
	const channelOptions = [
		{ value: 'sms', label: CHANNELS.channels.sms },
		{ value: 'bale', label: `${CHANNELS.channels.bale} (${CHANNELS.baleLater})`, disabled: true }
	];

	const tabs = [
		{ value: 'threads', label: CHANNELS.threadsTab },
		{ value: 'log', label: CHANNELS.logTab }
	];

	async function load() {
		failure = '';
		try {
			const [t, o] = await Promise.all([channelsThreads({ limit: 50 }), siteOverview().catch(() => null)]);
			threads = t.items;
			services = o?.services ?? null;
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void attempt;
		void load();
	});

	async function loadLog() {
		if (!threads) return;
		try {
			const all = await Promise.all(threads.slice(0, 20).map((t) => channelsThread(t.id)));
			log = all
				.flatMap((v) =>
					v.messages
						.filter((m) => m.direction === 'out')
						.map((m) => ({ ...m, who: v.contact ? (v.contact.name ?? CHANNELS.unnamedContact) : v.thread.address_masked }))
				)
				.sort((a, b) => b.at.localeCompare(a.at));
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		if (tab === 'log') void loadLog();
	});

	async function search() {
		unsearched = '';
		try {
			contacts = (await listEntities('crm_contact', { q: q || undefined, limit: 20 })).items;
		} catch (e) {
			contacts = null;
			unsearched = message(e);
		}
	}
	$effect(() => {
		if (starting) {
			void q;
			void search();
		}
	});

	async function begin() {
		if (busy || !chosen || !body.trim()) return;
		busy = true;
		note = '';
		try {
			const r = await channelsSend({ contact_id: chosen, channel, purpose, body: body.trim() });
			note = outcome(r);
			if (!r.refused) {
				starting = false;
				body = '';
				chosen = '';
			}
			// A refused first send can still have made the thread (its message
			// carries the code): the list shows it either way.
			await load();
			if (!r.refused && r.thread_id) open = r.thread_id;
		} catch (e) {
			note = message(e);
		} finally {
			busy = false;
		}
	}

	const shown = $derived((log ?? []).filter((m) => !stageFilter || m.stage === stageFilter));
</script>

<PageHeader title={CHANNELS.title}>
	{#snippet actions()}
		<Button variant="primary" onclick={() => ((starting = true), (note = ''))}>{CHANNELS.newConversation}</Button>
	{/snippet}
</PageHeader>

{#if services}
	<p class="chips">
		<Badge tone={services.sms.configured ? 'success' : 'neutral'}>{CHANNELS.smsChip(services.sms.configured)}</Badge>
		<Badge tone={services.bale.own_bot ? 'success' : 'neutral'}>{CHANNELS.baleChip(services.bale.own_bot)}</Badge>
	</p>
{/if}

<LoadState value={threads} error={failure} onretry={() => void attempt++} isEmpty={() => false}>
		<Tabs items={tabs} bind:value={tab} label={CHANNELS.tabs}>
			{#snippet panel(which)}
				{#if which === 'log'}
					<Select id="channels-stage" label={CHANNELS.stage} bind:value={stageFilter} options={[{ value: '', label: CHANNELS.allStages }, ...Object.entries(CHANNELS.stages).map(([value, label]) => ({ value, label }))]} />
					<LoadState value={log && shown} emptyTitle={CHANNELS.logEmpty} emptyIcon="empty">
						{#snippet children(shown)}
							<ul class="log">
								{#each shown as m (m.id)}
									{@const t = tick(m.stage)}
									<li>
										<span>{m.who} · <small>{jalali(m.at)}</small></span>
										<span class="tick {t.tone}">{t.mark} {m.stage ? CHANNELS.stages[m.stage] : ''}</span>
									</li>
								{/each}
							</ul>
						{/snippet}
					</LoadState>
				{:else}
					<LoadState value={threads} emptyTitle={CHANNELS.empty} emptyText={CHANNELS.emptyText} emptyIcon="empty">
						{#snippet children(threads)}
							<div class="split">
								<ul class="list">
									{#each threads as t (t.id)}
										<li>
											<button type="button" class:current={open === t.id} onclick={() => (open = t.id)}>
												<strong>{t.contact_name ?? CHANNELS.unknownContact}</strong>
												<small>{CHANNELS.channels[t.channel] ?? t.channel} · {jalali(t.last_at ?? undefined)}</small>
												{#if t.last_preview_masked}<small>{previewLine(t.last_preview_masked)}</small>{/if}
												{#if t.unread > 0}<Badge tone="info">{CHANNELS.unread(t.unread)}</Badge>{/if}
											</button>
										</li>
									{/each}
								</ul>
								<section>
									{#if open}
										{#key open}
											<Thread threadId={open} changed={() => void load()} />
										{/key}
									{:else}
										<p>{CHANNELS.pick}</p>
									{/if}
								</section>
							</div>
						{/snippet}
					</LoadState>
				{/if}
			{/snippet}
		</Tabs>
</LoadState>

<Dialog bind:open={starting} title={CHANNELS.newConversation} description="">
	<TextField id="channels-q" label={CHANNELS.searchContact} type="search" bind:value={q} />
	<LoadState value={contacts} error={unsearched} onretry={search} emptyTitle={CHANNELS.noContacts} small>
		{#snippet children(contacts)}
			<ul class="pick">
				{#each contacts as c (c.id)}
					<li>
						<button type="button" class:current={chosen === c.id} aria-pressed={chosen === c.id} onclick={() => (chosen = c.id)}>
							{String(c.data.name ?? '')} <bdi dir="ltr">{mask(c.data.phone)}</bdi>
						</button>
					</li>
				{/each}
			</ul>
		{/snippet}
	</LoadState>
	<Select id="channels-channel" label={CHANNELS.channel} hint={`${CHANNELS.channels.bale}: ${CHANNELS.baleLater}`} bind:value={channel as string} options={channelOptions} />
	<Select id="channels-purpose" label={CHANNELS.purpose} bind:value={purpose as string} options={Object.entries(CHANNELS.purposes).map(([value, label]) => ({ value, label }))} />
	<label for="channels-first">{CHANNELS.message}</label>
	<textarea id="channels-first" class="kit-input" rows="3" dir="auto" maxlength={MAX_BODY_CHARS} aria-describedby="channels-first-count" bind:value={body}></textarea>
	<small id="channels-first-count" aria-live="polite">{CHANNELS.count(body.length, MAX_BODY_CHARS)}</small>
	<ErrorLine message={note} />
	{#snippet actions()}
		<Button onclick={() => (starting = false)}>{CHANNELS.cancel}</Button>
		<Button variant="primary" disabled={busy || !chosen || !body.trim()} onclick={begin}>{busy ? CHANNELS.sending : CHANNELS.start}</Button>
	{/snippet}
</Dialog>

<style>
	.chips {
		display: flex;
		gap: var(--space-gap-inline);
	}
	.split {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-gap-stack);
	}
	@media (min-width: 48rem) {
		.split {
			grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
		}
	}
	ul {
		list-style: none;
		padding: 0;
	}
	.list button,
	.pick button {
		display: flex;
		flex-direction: column;
		inline-size: 100%;
		text-align: start;
		gap: 0.25rem;
		padding: var(--space-gap-inline);
		background: transparent;
		border: 0;
		border-block-end: 1px solid var(--color-border-default);
		color: inherit;
		font: inherit;
		cursor: pointer;
	}
	.list strong,
	.list small,
	.log span:first-child,
	.pick button {
		overflow-wrap: anywhere;
	}
	.current {
		background: var(--color-surface-raised);
	}
	small {
		color: var(--color-text-muted);
	}
	.log li {
		display: flex;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		padding-block: var(--space-gap-inline);
		border-block-end: 1px solid var(--color-border-default);
	}
	.ok {
		color: var(--color-state-success);
	}
	.warn {
		color: var(--color-state-warning);
	}
	.bad {
		color: var(--color-state-danger);
	}
	textarea {
		resize: none;
	}
</style>
