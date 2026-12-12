<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { ErrorPanel, Link, PageHeader, Skeleton, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { ObjectSchema } from '$lib/types';
	import { apptInfo, loadSettings, saveSettings } from '../data';
	import { inherits, type Settings, settingsPayload, shownSettings, showValue, ENGINE_DEFAULTS } from '../logic';
	import { SWITCHES } from '../messages';
	import { base } from '$app/paths';

	/**
	 * The site's booking switches: the one `booking_settings` row. It is
	 * created by the first save (key «site») and updated after; a switch the
	 * owner never set stays empty, so the engine's default keeps applying.
	 */
	let schema = $state<ObjectSchema | null>(null);
	let off = $state(false);
	let failure = $state('');
	let row = $state<{ id: string; version: number } | null>(null);
	/** What the row holds (the owner's own choices); the form shows these over the engine's defaults. */
	let stored = $state<Settings>({});
	let value = $state<Settings>({});
	let busy = $state(false);
	let errorCodes = $state<Record<string, string>>({});

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		try {
			const info = await apptInfo();
			const s = info?.booking_settings?.schema;
			if (!s) {
				off = true;
				return;
			}
			const found = await loadSettings();
			row = found ? { id: found.id, version: found.version } : null;
			stored = found?.data ?? {};
			value = shownSettings(stored);
			// The row key is fixed; it is not a choice. The form shows only once `value` is whole.
			schema = { ...s, properties: { ...s.properties, key: { ...s.properties?.key, 'x-hidden': true } } };
		} catch (e) {
			failure = message(e);
		}
	}
	$effect(() => {
		void load();
	});

	function note(name: string): string | undefined {
		if (!(name in ENGINE_DEFAULTS)) return undefined;
		return inherits(name, value, stored)
			? `${SWITCHES.engineDefault}: ${showValue(ENGINE_DEFAULTS[name], schema?.properties?.[name])}`
			: SWITCHES.yours;
	}

	async function save(v: Record<string, unknown>) {
		busy = true;
		errorCodes = {};
		try {
			const data = settingsPayload(v, stored);
			row = await saveSettings(row, data);
			stored = data;
			toasts.show(SWITCHES.saved, 'success');
		} catch (e) {
			toasts.show(message(e), 'danger');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={SWITCHES.title} description={SWITCHES.intro}>
	{#snippet actions()}
		<Link href="{base}/appointments">{SWITCHES.back}</Link>
	{/snippet}
</PageHeader>

{#if off}
	<p class="note">{SWITCHES.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={load} />
{:else if !schema}
	<Skeleton lines={8} />
{:else}
	<SchemaForm {schema} bind:value {errorCodes} {busy} {note} onsubmit={save} />
{/if}

<style>
	.note {
		color: var(--color-text-muted);
	}
</style>
