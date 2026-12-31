<script lang="ts">
	import { getContext } from 'svelte';
	import { LEAVING, type Leaving } from './leaving';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import { listParts } from '../../routes/modules/parts';
	import { ErrorPanel, Link, Skeleton, Toggle } from '$lib/components';
	import { jalaliDate } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { MODULES } from '$lib/messages/modules';
	import type { ModuleInfo } from '$lib/types';
	import Unlock from '../../routes/modules/Unlock.svelte';

	/**
	 * The site's modules as switches (#366). A pack switches on what the
	 * business uses; the owner turns the rest on here (the full CRM, say).
	 * The kernel is always on and not listed; the control room's module is
	 * listed only where it is already on (the operator's own site). The menu
	 * is built once per load, so a switch reloads the page.
	 */
	/** What the route was handed: its own way of leaving the page. */
	const given = getContext<Leaving | undefined>(LEAVING);
	let {
		reload = given?.reload ?? (() => window.location.reload()),
		land = given?.land ?? ((path) => window.location.assign(path)),
		list = listParts,
		send = runCommand
	}: Leaving & { list?: typeof listParts; send?: typeof runCommand } = $props();

	let items = $state<ModuleInfo[]>([]);
	let loaded = $state(false);
	let loadError = $state('');
	let error = $state('');
	let notice = $state('');
	let busy = $state<string | null>(null);

	/** The feature whose sheet to open, after a top-up; only one the server lists matches. */
	const wanted = $derived(page.url.searchParams.get('unlock'));
	/** Once open, the address forgets it, so a reload does not reopen the sheet. */
	const opened = () => goto(`${base}/modules`, { replaceState: true, keepFocus: true, noScroll: true });

	async function load() {
		loadError = '';
		try {
			items = await list();
			loaded = true;
		} catch (e) {
			loadError = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		load();
	});

	async function flip(m: ModuleInfo, on: boolean) {
		busy = m.id;
		error = '';
		notice = '';
		try {
			await send('modules.set_enabled', { module: m.id, enabled: on });
			notice = MODULES.switched(m.label, on);
			reload();
		} catch (e) {
			error = `${MODULES.failed} ${e instanceof Problem ? problemMessage(e) : NETWORK_ERROR}`;
			await load();
		} finally {
			busy = null;
		}
	}
</script>

{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if notice}<p class="notice" role="status">{notice}</p>{/if}

{#snippet records(m: ModuleInfo)}
	{#if m.locked?.readable && m.entities.length}
		<ul class="records">
			{#each m.entities as e (e.type)}
				<li><Link href="{base}/e/{e.type}">{MODULES.view(e.label_plural)}</Link></li>
			{/each}
		</ul>
	{/if}
{/snippet}

{#if loadError}
	<ErrorPanel message={loadError} onretry={load} />
{:else if !loaded}
	<Skeleton lines={4} />
{:else}
	<ul class="modules">
		{#each items as m (m.id)}
			<li class="card" id="module-card-{m.id}">
				{#if m.locked && !m.enabled}
					<h2 id="module-{m.id}">{m.label}</h2>
					<Unlock module={m} {reload} {land} openNow={wanted === m.id} onopened={opened} />
					{@render records(m)}
				{:else}
					<Toggle id="module-{m.id}" label={m.label} checked={m.enabled} disabled={busy !== null} showState={!m.waits_for} onchange={(v) => flip(m, v)} />
					{#if MODULES.about[m.id]}<p class="about">{MODULES.about[m.id]}</p>{/if}
					{#if m.waits_for}<p class="muted">{MODULES.waits(m.waits_for)}</p>{/if}
					{#if m.reason}<p class="muted">{MODULES.auto}</p>{/if}
					{#if m.paid_until && !m.renewable}<p class="muted">{MODULES.until(m.label, jalaliDate(m.paid_until))}</p>{/if}
					{#if m.locked || m.renewable}<Unlock module={m} {reload} {land} openNow={wanted === m.id} onopened={opened} />{/if}
					{@render records(m)}
				{/if}
			</li>
		{/each}
	</ul>
{/if}

<style>
	.modules {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 22rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.records {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		font-size: var(--font-size-sm);
	}
	.card {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		min-inline-size: 0;
	}
	h2 {
		margin: 0;
		font-size: inherit;
	}
	.about,
	.muted {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.error {
		color: var(--color-state-danger);
	}
</style>
