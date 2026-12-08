<script lang="ts">
	import { faDigits } from '../digits';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * A JSON value as a collapsible tree (native `<details>`, so it works with
	 * the keyboard and screen readers without extra code). JSON is code: it is
	 * laid out left to right and keeps Latin digits; strings that hold Persian
	 * still render RTL inside their quotes.
	 */
	let {
		value,
		label = KIT_DATA.json,
		open = 1
	}: {
		value: unknown;
		label?: string;
		/** Levels open at first. */
		open?: number;
	} = $props();

	const isObj = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
</script>

{#snippet leaf(v: unknown)}
	{#if v === null}<span class="null">null</span>
	{:else if typeof v === 'string'}<span class="str">"<bdi>{v}</bdi>"</span>
	{:else if typeof v === 'number'}<span class="num">{v}</span>
	{:else if typeof v === 'boolean'}<span class="bool">{String(v)}</span>
	{:else}<span class="null">{String(v)}</span>{/if}
{/snippet}

{#snippet node(v: unknown, depth: number)}
	{#if Array.isArray(v) || isObj(v)}
		{@const entries = Array.isArray(v) ? v.map((x, i) => [String(i), x] as const) : Object.entries(v)}
		{@const brackets = Array.isArray(v) ? ['[', ']'] : ['{', '}']}
		{#if entries.length === 0}
			<span class="punct">{brackets[0]}{brackets[1]}</span>
		{:else}
			<details open={depth < open}>
				<summary
					><span class="punct">{brackets[0]}</span><span class="count" dir="rtl"
						>{Array.isArray(v) ? KIT_DATA.items(faDigits(entries.length)) : KIT_DATA.keys(faDigits(entries.length))}</span
					><span class="punct closed">{brackets[1]}</span></summary
				>
				<ul>
					{#each entries as [k, x] (k)}
						<li>
							{#if !Array.isArray(v)}<span class="key">"<bdi>{k}</bdi>"</span><span class="punct">: </span>{/if}{@render node(x, depth + 1)}
						</li>
					{/each}
				</ul>
				<span class="punct">{brackets[1]}</span>
			</details>
		{/if}
	{:else}
		{@render leaf(v)}
	{/if}
{/snippet}

<div class="json" dir="ltr" role="group" aria-label={label}>{@render node(value, 0)}</div>

<style>
	.json {
		font-family: ui-monospace, 'SFMono-Regular', Menlo, Consolas, monospace;
		font-size: var(--font-size-sm);
		line-height: 1.7;
		text-align: left;
		padding: 0.75rem;
		background: var(--color-surface-sunken);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		overflow-x: auto;
		color: var(--color-text-default);
	}
	details {
		display: inline;
	}
	details[open] {
		display: block;
	}
	summary {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		min-block-size: 1.75rem;
		cursor: pointer;
		border-radius: calc(var(--radius-control) / 2);
		list-style-position: outside;
	}
	summary:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	details[open] > summary .closed,
	details[open] > summary .count {
		display: none;
	}
	.count {
		font-family: inherit;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	ul {
		list-style: none;
		margin: 0;
		padding-inline-start: 1.25rem;
		border-inline-start: 1px dashed var(--color-border-default);
	}
	.key {
		color: var(--color-text-brand);
	}
	.punct,
	.null,
	.bool {
		color: var(--color-text-muted);
	}
	.str,
	.num {
		color: var(--color-text-default);
	}
</style>
