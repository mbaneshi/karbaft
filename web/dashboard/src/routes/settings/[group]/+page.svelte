<script lang="ts">
	import { page } from '$app/state';
	import { getSettings, putSettings, schema } from '$lib/api/settings';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { Errors, Group } from '$lib/types';

	let group = $state<Group | null>(null);
	let value = $state<Record<string, unknown>>({});
	let version = $state(0);
	let errorCodes = $state<Errors>({});
	let message = $state('');
	let failure = $state('');
	let busy = $state(false);

	$effect(() => {
		const name = page.params.group ?? '';
		group = null;
		message = failure = '';
		errorCodes = {};
		(async () => {
			try {
				const [s, got] = await Promise.all([schema(), getSettings(name)]);
				group = s.groups.find((g) => g.group === name) ?? null;
				value = got.value;
				version = got.version;
				if (!group) failure = 'گروه تنظیمات یافت نشد.';
			} catch (e) {
				failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			}
		})();
	});

	async function save(v: Record<string, unknown>) {
		if (!group) return;
		busy = true;
		message = failure = '';
		errorCodes = {};
		try {
			const res = await putSettings(group.group, v, version);
			version = res.version;
			message = 'ذخیره شد';
		} catch (e) {
			if (!(e instanceof Problem)) failure = NETWORK_ERROR;
			else {
				if (e.status === 422) errorCodes = e.error_codes ?? {};
				failure = problemMessage(e);
			}
		} finally {
			busy = false;
		}
	}
</script>

{#if group}
	<h1>{group.label}</h1>
	{#if errorCodes['']}<p class="error" role="alert">{fieldMessage(errorCodes[''])}</p>{/if}
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	{#if message}<p class="ok" role="status">{message}</p>{/if}
	<SchemaForm schema={group.schema} bind:value {errorCodes} {busy} onsubmit={save} />
{:else if failure}
	<p class="error" role="alert">{failure}</p>
{/if}
