<script lang="ts">
	import { untrack } from 'svelte';
	import { UI } from '$lib/messages/ui';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { ObjectSchema, SourceInfo } from '$lib/types';

	/**
	 * What a block that reads shows (UI primitives stage 4a) as a fold: the
	 * source's filters and how many items. The source itself is the block's
	 * own (its catalogue entry names it). It edits a copy and writes `bind`
	 * back only when it differs from what the block holds: a value set writes
	 * it, every value cleared removes `bind`, so opening and closing the fold
	 * changes nothing.
	 */
	let {
		idPrefix,
		source,
		read,
		write
	}: {
		idPrefix: string;
		source: SourceInfo;
		/** The block's `bind` (absent: undefined). */
		read: () => Record<string, unknown> | undefined;
		/** Sets `bind`, or removes it for `undefined`. */
		write: (bind: Record<string, unknown> | undefined) => void;
	} = $props();

	const FILTER_LABELS: Record<string, string> = { category: UI.bindFilterCategory };

	// svelte-ignore state_referenced_locally
	const filters = source.filters;
	// svelte-ignore state_referenced_locally
	const schema: ObjectSchema = {
		type: 'object',
		'x-order': [...(filters.length ? ['where'] : []), 'limit'],
		properties: {
			...(filters.length
				? {
						where: {
							type: 'object',
							'x-label': UI.bindWhere,
							'x-order': filters,
							properties: Object.fromEntries(
								filters.map((f) => [f, { type: 'string', maxLength: 100, 'x-label': FILTER_LABELS[f] ?? f }])
							)
						}
					}
				: {}),
			limit: { type: ['integer', 'null'], minimum: 1, maximum: source.max_limit, 'x-label': UI.bindLimit }
		}
	};

	/** The binding a set of values makes: only what is set; nothing set is no binding. */
	function normal(where: Record<string, unknown>, limit: unknown): Record<string, unknown> | undefined {
		const set = Object.fromEntries(
			filters.filter((f) => where[f] !== undefined && where[f] !== null && where[f] !== '').map((f) => [f, where[f]])
		);
		const hasLimit = typeof limit === 'number' && !Number.isNaN(limit);
		if (!Object.keys(set).length && !hasLimit) return undefined;
		return {
			from: source.name,
			...(Object.keys(set).length ? { where: set } : {}),
			...(hasLimit ? { limit } : {})
		};
	}
	const held = () => {
		const b = read();
		return normal((b?.where as Record<string, unknown>) ?? {}, b?.limit);
	};

	// svelte-ignore state_referenced_locally
	const first = read();
	let local = $state<Record<string, unknown>>({
		...(filters.length
			? { where: Object.fromEntries(filters.map((f) => [f, (first?.where as Record<string, unknown>)?.[f] ?? ''])) }
			: {}),
		limit: first?.limit ?? null
	});

	$effect(() => {
		const next = normal((local.where as Record<string, unknown>) ?? {}, local.limit);
		if (JSON.stringify(next) !== JSON.stringify(untrack(held))) write(next);
	});
</script>

<details class="bind">
	<summary>{UI.bindData}</summary>
	<SchemaForm bare {idPrefix} {schema} bind:value={local} />
</details>

<style>
	.bind {
		margin-block-end: var(--space-gap-inline);
	}
	.bind > summary {
		min-block-size: var(--size-touch);
		padding-block: 0.6rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
		cursor: pointer;
	}
</style>
