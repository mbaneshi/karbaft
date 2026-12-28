<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Combobox from '$lib/components/Combobox.svelte';
	import type { Option } from '$lib/components/types';
	import { NETWORK_ERROR } from '$lib/api';
	import { getEntity, listEntities } from '$lib/api/entities';
	import { modules } from '$lib/api/modules';
	import { UI } from '$lib/messages/ui';
	import { rowTitle } from '$lib/entityTitle';
	import type { EntityInfo, EntityRow, FieldSchema } from '$lib/types';

	/**
	 * An `x-ref` field: the id of a row of another entity type, picked by its
	 * title from a list searched on the server. An optional reference (the
	 * schema allows null) can be cleared.
	 */
	let {
		id,
		label,
		field,
		value = $bindable(null),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string | null; error?: string; required?: boolean } = $props();

	const target = $derived(field['x-ref'] ?? '');
	const optional = $derived(
		(Array.isArray(field.type) && field.type.includes('null')) || (field.anyOf ?? []).some((a) => a.type === 'null')
	);

	let info = $state<EntityInfo | null>(null);
	let options = $state<Option[]>([]);
	/** The picked row, kept so its title shows even when a search left it out. */
	let current = $state<Option | null>(null);
	let searchFailure = $state('');
	let seq = 0;

	/** A row that is switched off says so, wherever its title is shown. */
	function titleOf(r: EntityRow): string {
		const title = rowTitle(info, r.data) ?? r.id;
		return r.data.active === false ? `${title} (${UI.refOff})` : title;
	}

	async function search(q: string) {
		if (!info) return;
		const mine = ++seq;
		options = [];
		searchFailure = '';
		try {
			const res = await listEntities(target, { q: q || undefined, limit: 20 });
			// Switched-off rows last: a new link is rarely meant for them.
			const rows = [...res.items].sort((a, b) => Number(a.data.active === false) - Number(b.data.active === false));
			if (mine === seq) options = rows.map((r) => ({ value: r.id, label: titleOf(r) }));
		} catch {
			if (mine === seq) {
				options = [];
				searchFailure = NETWORK_ERROR;
			}
		}
	}

	$effect(() => {
		const t = target;
		modules().then((mods) => {
			info = mods.flatMap((m) => m.entities).find((e) => e.type === t) ?? null;
			void search('');
		});
	});

	$effect(() => {
		const v = value;
		if (!info || !v || current?.value === v) return;
		const known = options.find((o) => o.value === v);
		if (known) {
			current = known;
			return;
		}
		getEntity(target, v).then(
			(r) => (current = { value: v, label: titleOf(r) }),
			() => (current = { value: v, label: UI.refRemoved })
		);
	});

	const shown = $derived(current && !options.some((o) => o.value === current!.value) ? [current, ...options] : options);

	function pick(v: string) {
		const o = shown.find((x) => x.value === v);
		if (o) current = o;
		value = v === '' ? (optional ? null : '') : v;
	}
</script>

<div class="ref">
	{#key current?.value ?? ''}
		<Combobox
			{id}
			{label}
			{required}
			options={shown}
			hint={field['x-hint'] ?? UI.refHint}
			error={error ?? searchFailure}
			bind:value={() => value ?? '', pick}
			onsearch={(q) => void search(q)}
		/>
	{/key}
	{#if optional && value}
		<Button
			variant="quiet"
			icon="close"
			aria-label={`${UI.refClear}: ${label}`}
			title={UI.refClear}
			onclick={() => {
				current = null;
				value = null;
			}}
		/>
	{/if}
</div>

<style>
	.ref {
		display: flex;
		align-items: end;
		gap: var(--space-gap-inline);
	}
	.ref > :global(:first-child) {
		flex: 1;
		min-inline-size: 0;
	}
</style>
