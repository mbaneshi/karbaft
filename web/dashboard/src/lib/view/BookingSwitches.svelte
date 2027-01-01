<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { runCommand } from '$lib/api/commands';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { siteOverview } from '$lib/api/overview';
	import { ErrorPanel, Link, Skeleton, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { ObjectSchema } from '$lib/types';
	import { apptInfo, loadSettings, saveSettings } from '../../routes/appointments/data';
	import { inherits, ownChoices, type Settings, settingsPayload, shownSettings, showValue, ENGINE_DEFAULTS, withoutCleared } from '../../routes/appointments/logic';
	import { APPT, SWITCHES } from '../../routes/appointments/messages';
	import WorkingHours from '../../routes/appointments/settings/WorkingHours.svelte';
	import { base } from '$app/paths';

	/**
	 * The site's booking switches: the one `booking_settings` row. It is
	 * created by the first save (key «site») and updated after; a switch the
	 * owner never set stays empty, so the engine's default keeps applying.
	 *
	 * A whole piece: the heading is the document's (`lib/screens/appointments-settings.json`).
	 */
	let {
		read = apptInfo,
		readRow = loadSettings,
		keep = saveSettings,
		overview = siteOverview,
		run = runCommand
	}: { read?: typeof apptInfo; readRow?: typeof loadSettings; keep?: typeof saveSettings; overview?: typeof siteOverview; run?: typeof runCommand } = $props();
	let schema = $state<ObjectSchema | null>(null);
	let off = $state(false);
	let failure = $state('');
	let row = $state<{ id: string; version: number } | null>(null);
	/** What the row holds (the owner's own choices); the form shows these over the engine's defaults. */
	let stored = $state<Settings>({});
	let value = $state<Settings>({});
	let busy = $state(false);
	/** Switches the owner reset to the default since the last save: saving removes their override. */
	let cleared = $state<string[]>([]);
	const reset = {
		show: (name: string) => name in ENGINE_DEFAULTS && !inherits(name, value, withoutCleared(stored, value, cleared)),
		apply: (name: string) => {
			value[name] = structuredClone(ENGINE_DEFAULTS[name]);
			if (name in stored) cleared = [...cleared, name];
		}
	};
	let errorCodes = $state<Record<string, string>>({});
	/** No SMS service is set up on the server (unknown, e.g. without access to the overview: no warning). */
	let noSms = $state(false);
	const smsCodeOn = $derived((value.sms_code ?? ENGINE_DEFAULTS.sms_code) === true);

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		try {
			const info = await read();
			const s = info?.booking_settings?.schema;
			if (!s) {
				off = true;
				return;
			}
			overview()
				.then((o) => (noSms = !o.services.sms.configured))
				.catch(() => (noSms = false));
			const found = await readRow();
			row = found ? { id: found.id, version: found.version } : null;
			stored = ownChoices(found?.data ?? {});
			value = shownSettings(stored, s);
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
		return inherits(name, value, withoutCleared(stored, value, cleared))
			? `${SWITCHES.engineDefault}: ${showValue(ENGINE_DEFAULTS[name], schema?.properties?.[name])}`
			: SWITCHES.yours;
	}

	async function save(v: Record<string, unknown>) {
		busy = true;
		errorCodes = {};
		try {
			const data = settingsPayload(v, withoutCleared(stored, v, cleared));
			row = await keep(row, data);
			stored = data;
			cleared = [];
			toasts.show(SWITCHES.saved, 'success');
		} catch (e) {
			if (e instanceof Problem && e.status === 422) errorCodes = e.error_codes ?? {};
			toasts.show(message(e), 'danger');
		} finally {
			busy = false;
		}
	}
</script>

{#if off}
	<p class="note">{SWITCHES.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={load} />
{:else if !schema}
	<Skeleton lines={8} />
{:else}
	{#if noSms && smsCodeOn}<p class="warning" role="alert">{APPT.noSms}</p>{/if}
	<Write frozen><WorkingHours {run} />
	<SchemaForm {schema} bind:value {errorCodes} {busy} {note} {reset} onsubmit={save} /></Write>
{/if}

<style>
	.note {
		color: var(--color-text-muted);
	}
	.warning {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-state-danger);
	}
</style>
