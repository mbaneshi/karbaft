<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { page } from '$app/state';
	import { createEntity, deleteEntity, getEntity, revisions as fetchRevisions, updateEntity } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import { entityPayload, fillDefaults } from '$lib/entityPayload';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import Revisions from '$lib/Revisions.svelte';
	import type { EntityInfo, Errors, Revision } from '$lib/types';

	let info = $state<EntityInfo | null>(null);
	let value = $state<Record<string, unknown>>({});
	let original = $state<Record<string, unknown>>({});
	let version = $state(0);
	let errorCodes = $state<Errors>({});
	let failure = $state('');
	let message = $state('');
	let conflict = $state(false);
	let confirming = $state(false);
	let busy = $state(false);
	let history = $state<Revision[]>([]);
	let restored = $state(false);

	const type = $derived(page.params.type ?? '');
	const id = $derived(page.params.id ?? '');
	const isNew = $derived(id === 'new');

	/** Widgets bind every field, so each property needs a value of its widget's type. */
	function withDefaults(e: EntityInfo, data: Record<string, unknown>) {
		const out = { ...data };
		fillDefaults(e.schema, out);
		return out;
	}

	function fail(e: unknown) {
		if (!(e instanceof Problem)) {
			failure = NETWORK_ERROR;
			return;
		}
		if (e.status === 422) {
			// entity pointers are `/data/<field>`; SchemaForm wants `/<field>`
			errorCodes = Object.fromEntries(
				Object.entries(e.error_codes ?? {}).map(([k, v]) => [k.replace(/^\/data(?=\/|$)/, ''), v])
			);
		}
		conflict = e.code === 'entity.conflict';
		failure = problemMessage(e);
	}

	async function load() {
		failure = message = '';
		errorCodes = {};
		conflict = false;
		confirming = false;
		restored = false;
		history = [];
		try {
			const mods = await modules();
			const found =
				mods.filter((m) => m.enabled).flatMap((m) => m.entities).find((e) => e.type === type) ??
				null;
			if (!found) {
				failure = UI.notFound;
				return;
			}
			if (isNew) {
				original = {};
				value = withDefaults(found, {});
				version = 0;
			} else {
				const row = await getEntity(type, id);
				original = row.data;
				value = withDefaults(found, row.data);
				version = row.version;
				void loadHistory();
			}
			info = found;
		} catch (e) {
			fail(e);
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

	/** Loads a revision into the form, unsaved; the version check still applies on save. */
	function restore(data: Record<string, unknown>) {
		if (!info) return;
		value = withDefaults(info, structuredClone($state.snapshot(data)));
		restored = true;
		message = '';
		errorCodes = {};
	}

	$effect(() => {
		void type;
		void id;
		info = null;
		load();
	});

	async function save(form: Record<string, unknown>) {
		const v = entityPayload(info!.schema, form, original);
		busy = true;
		failure = message = '';
		errorCodes = {};
		conflict = false;
		try {
			if (isNew) {
				await createEntity(type, v);
				await goto(`${base}/e/${type}`);
			} else {
				version = (await updateEntity(type, id, v, version)).version;
				original = v;
				restored = false;
				message = UI.saved;
				void loadHistory();
			}
		} catch (e) {
			fail(e);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		busy = true;
		failure = '';
		try {
			await deleteEntity(type, id, version);
			await goto(`${base}/e/${type}`);
		} catch (e) {
			confirming = false;
			fail(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if info}
	<h1>{info.label}</h1>
	{#if errorCodes['']}<p class="error" role="alert">{fieldMessage(errorCodes[''])}</p>{/if}
	{#if failure}
		<p class="error" role="alert">{failure}</p>
		{#if conflict}<button type="button" onclick={load}>{UI.reload}</button>{/if}
	{/if}
	{#if message}<p class="ok" role="status">{message}</p>{/if}
	{#if restored}<p class="notice" role="status">{UI.restoredNotice}</p>{/if}
	<SchemaForm schema={info.schema} bind:value {errorCodes} {busy} onsubmit={save} />
	{#if !isNew}
		{#if confirming}
			<p>{UI.confirmDelete}</p>
			<button type="button" disabled={busy} onclick={remove}>{UI.confirmYes}</button>
			<button type="button" onclick={() => (confirming = false)}>{UI.cancel}</button>
		{:else}
			<button type="button" onclick={() => (confirming = true)}>{UI.delete}</button>
		{/if}
	{/if}
	{#if !isNew}<Revisions revisions={history} onrestore={restore} />{/if}
{:else if failure}
	<p class="error" role="alert">{failure}</p>
{/if}
