<script lang="ts">
	import { getEntity } from '$lib/api/entities';
	import { rowTitle } from '$lib/entityTitle';
	import { jalali } from '$lib/jalali';
	import { UI } from '$lib/messages/ui';
	import { enumOptions, orderedFields } from '$lib/schemaFields';
	import type { EntityInfo, FieldSchema } from '$lib/types';
	import { LOCALE } from '$lib/i18n';
	import { MODULES } from '$lib/messages/modules';

	/** One record as text, for a module that may be read and not changed. */
	let { info, data }: { info: EntityInfo; data: Record<string, unknown> } = $props();

	/** Titles of the records this one points at. */
	let titles = $state<Record<string, string>>({});
	const fields = $derived(orderedFields(info.schema));

	$effect(() => {
		for (const [name, f] of fields) {
			const id = data[name];
			const type = f['x-ref'];
			if (!type || typeof id !== 'string' || !id) continue;
			getEntity(type, id).then(
				(r) => (titles = { ...titles, [name]: rowTitle(null, r.data) ?? String(r.data.name ?? r.data.title ?? UI.refRemoved) }),
				() => (titles = { ...titles, [name]: UI.refRemoved })
			);
		}
	});

	function text(name: string, f: FieldSchema): string {
		const v = data[name];
		if (v === undefined || v === null || v === '' || (Array.isArray(v) && !v.length)) return '—';
		if (f['x-ref']) return titles[name] ?? '…';
		if (f.enum) return enumOptions(f).find((o) => o.value === v)?.label ?? String(v);
		if (typeof v === 'boolean') return v ? MODULES.yes : MODULES.no;
		if (f['x-widget'] === 'datetime' && typeof v === 'string') return jalali(v);
		if (typeof v === 'number') return v.toLocaleString(LOCALE === 'en' ? 'en-US' : 'fa-IR', { useGrouping: f['x-widget'] === 'money' });
		return typeof v === 'string' ? v : JSON.stringify(v);
	}
</script>

<dl>
	{#each fields as [name, f] (name)}
		<div><dt>{f['x-label'] ?? name}</dt><dd>{text(name, f)}</dd></div>
	{/each}
</dl>

<style>
	dl {
		display: grid;
		gap: var(--space-gap-stack);
		margin: 0;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	dt {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	dd {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
</style>
