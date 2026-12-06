<script lang="ts">
	import { page } from '$app/state';
	import { getSettings, NETWORK_ERROR, Problem, putSettings, schema } from '$lib/api';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { Errors, Group } from '$lib/types';

	const CONFLICT = 'این تنظیمات در جای دیگری تغییر کرده. صفحه را تازه کنید.';

	let group = $state<Group | null>(null);
	let value = $state<Record<string, unknown>>({});
	let version = $state(0);
	let errors = $state<Errors>({});
	let message = $state('');
	let failure = $state('');
	let busy = $state(false);

	$effect(() => {
		const name = page.params.group ?? '';
		group = null;
		message = failure = '';
		errors = {};
		(async () => {
			try {
				const [s, got] = await Promise.all([schema(), getSettings(name)]);
				group = s.groups.find((g) => g.group === name) ?? null;
				value = got.value;
				version = got.version;
				if (!group) failure = 'گروه تنظیمات یافت نشد.';
			} catch (e) {
				failure = e instanceof Problem ? e.detail : NETWORK_ERROR;
			}
		})();
	});

	async function save(v: Record<string, unknown>) {
		if (!group) return;
		busy = true;
		message = failure = '';
		errors = {};
		try {
			const res = await putSettings(group.group, v, version);
			version = res.version;
			message = 'ذخیره شد';
		} catch (e) {
			if (!(e instanceof Problem)) failure = NETWORK_ERROR;
			else if (e.code === 'settings.conflict' || e.status === 409) failure = CONFLICT;
			else if (e.status === 422) errors = e.errors ?? {};
			else failure = e.detail;
		} finally {
			busy = false;
		}
	}
</script>

{#if group}
	<h1>{group.label}</h1>
	{#if errors['']}<p class="error" role="alert">{errors['']}</p>{/if}
	{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	{#if message}<p class="ok" role="status">{message}</p>{/if}
	<SchemaForm schema={group.schema} bind:value {errors} {busy} onsubmit={save} />
{:else if failure}
	<p class="error" role="alert">{failure}</p>
{/if}
