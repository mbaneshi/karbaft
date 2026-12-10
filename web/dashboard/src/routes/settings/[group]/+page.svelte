<script lang="ts">
	import { page } from '$app/state';
	import { getSettings, putSettings, schema } from '$lib/api/settings';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, ErrorPanel, PageHeader, Skeleton, toasts } from '$lib/components';
	import { fieldMessage, problemMessage } from '$lib/messages';
	import { KIT } from '$lib/messages/kit';
	import { SETTINGS } from '$lib/messages/settings';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import { settingsValue } from '$lib/entityPayload';
	import type { Errors, Group } from '$lib/types';
	import ThemePreview from '../ThemePreview.svelte';
	import { labelsOf } from '../preview';

	let group = $state<Group | null>(null);
	let value = $state<Record<string, unknown>>({});
	let version = $state(0);
	let errorCodes = $state<Errors>({});
	let failure = $state('');
	let loadFailure = $state('');
	let conflict = $state(false);
	let busy = $state(false);
	let loading = $state(true);
	let reloadKey = $state(0);

	$effect(() => {
		const name = page.params.group ?? '';
		void reloadKey;
		group = null;
		loading = true;
		failure = loadFailure = '';
		conflict = false;
		errorCodes = {};
		(async () => {
			try {
				const [s, got] = await Promise.all([schema(), getSettings(name)]);
				const found = s.groups.find((g) => g.group === name) ?? null;
				value = found ? settingsValue(found.schema, got.value) : got.value;
				group = found;
				version = got.version;
				if (!group) loadFailure = SETTINGS.notFound;
			} catch (e) {
				loadFailure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			} finally {
				loading = false;
			}
		})();
	});

	async function save(v: Record<string, unknown>) {
		if (!group) return;
		busy = true;
		failure = '';
		conflict = false;
		errorCodes = {};
		try {
			const res = await putSettings(group.group, v, version);
			version = res.version;
			toasts.show(SETTINGS.saved, 'success');
		} catch (e) {
			if (!(e instanceof Problem)) failure = NETWORK_ERROR;
			else {
				if (e.status === 422) errorCodes = e.error_codes ?? {};
				conflict = e.status === 409;
				const root = errorCodes[''];
				failure = root
					? fieldMessage(root)
					: e.status === 422
						? SETTINGS.fixErrors
						: conflict
							? SETTINGS.conflict
							: problemMessage(e);
			}
		} finally {
			busy = false;
		}
	}

	const isTheme = $derived(group?.group === 'theme');
	const labels = $derived(labelsOf(group?.schema.properties));
</script>

{#if group}
	<PageHeader title={group.label} description={SETTINGS.description[group.group]} />
	<div class="screen" class:with-preview={isTheme}>
		<div class="form">
			{#if failure}
				<div class="failure" role="alert">
					<p>{failure}</p>
					{#if conflict}<Button onclick={() => void reloadKey++}>{SETTINGS.reload}</Button>{/if}
				</div>
			{/if}
			<SchemaForm schema={group.schema} bind:value {errorCodes} {busy} onsubmit={save} />
		</div>
		{#if isTheme}
			<div class="side">
				<ThemePreview {value} {labels} onsuggest={(f, c) => (value[f] = c)} />
			</div>
		{/if}
	</div>
{:else if loadFailure}
	<ErrorPanel message={loadFailure} onretry={() => void reloadKey++} />
{:else if loading}
	<div class="loading" role="status" aria-busy="true">
		<span class="kit-visually-hidden">{KIT.loading}</span>
		<Skeleton lines={4} height="var(--size-touch)" />
	</div>
{/if}

<style>
	.screen {
		display: grid;
		gap: var(--space-gap-section);
		max-inline-size: 40rem;
	}
	.screen.with-preview {
		max-inline-size: none;
	}
	@media (min-width: 64rem) {
		.screen.with-preview {
			grid-template-columns: minmax(18rem, 26rem) minmax(0, 1fr);
			align-items: start;
		}
		.side {
			position: sticky;
			inset-block-start: var(--space-gap-stack);
		}
	}
	.form,
	.side {
		min-inline-size: 0;
	}
	.failure {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-danger);
		border-radius: var(--radius-card);
		color: var(--color-state-danger);
	}
	.failure p {
		margin: 0;
	}
	.loading {
		display: grid;
		gap: var(--space-gap-stack);
		max-inline-size: 40rem;
	}
</style>
