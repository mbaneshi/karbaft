<script lang="ts">
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import type { EntityInfo, EntityRow } from '$lib/types';

	let info = $state<EntityInfo | null>(null);
	let rows = $state<EntityRow[]>([]);
	let next = $state<string | null>(null);
	let q = $state('');
	let failure = $state('');
	let busy = $state(false);
	let seq = 0;

	const type = $derived(page.params.type ?? '');

	function fail(e: unknown) {
		failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
	}

	async function load(append: boolean) {
		const mine = ++seq;
		busy = true;
		failure = '';
		try {
			const res = await listEntities(type, { q, after: append && next ? next : undefined });
			if (mine !== seq) return;
			rows = append ? [...rows, ...res.items] : res.items;
			next = res.next;
		} catch (e) {
			if (mine === seq) fail(e);
		} finally {
			if (mine === seq) busy = false;
		}
	}

	$effect(() => {
		const t = type;
		info = null;
		rows = [];
		next = null;
		q = '';
		failure = '';
		(async () => {
			try {
				const mods = await modules();
				info =
					mods.filter((m) => m.enabled).flatMap((m) => m.entities).find((e) => e.type === t) ??
					null;
				if (!info) failure = UI.notFound;
				else await load(false);
			} catch (e) {
				fail(e);
			}
		})();
	});

	function title(r: EntityRow): string {
		const v = info ? r.data[info.title_field] : undefined;
		return typeof v === 'string' && v !== '' ? v : String(v ?? r.id);
	}
</script>

{#if info}
	<h1>{info.label_plural}</h1>
	<form
		role="search"
		onsubmit={(e) => {
			e.preventDefault();
			load(false);
		}}
	>
		<input type="search" bind:value={q} placeholder={UI.search} aria-label={UI.search} />
		<button type="submit" disabled={busy}>{UI.search}</button>
		<a href="{base}/e/{type}/new">{UI.new}</a>
	</form>
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	<table>
		<thead><tr><th>{UI.title}</th><th>{UI.updatedAt}</th></tr></thead>
		<tbody>
			{#each rows as r (r.id)}
				<tr>
					<td><a href="{base}/e/{type}/{encodeURIComponent(r.id)}">{title(r)}</a></td>
					<td>{jalali(r.updated_at)}</td>
				</tr>
			{/each}
		</tbody>
	</table>
	{#if rows.length === 0 && !busy && !failure}<p>{UI.empty}</p>{/if}
	{#if next}<button type="button" disabled={busy} onclick={() => load(true)}>{UI.more}</button>{/if}
{:else if failure}
	<p class="error" role="alert">{failure}</p>
{/if}
