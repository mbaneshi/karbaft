<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import EmptyState from './EmptyState.svelte';
	import ErrorLine from './ErrorLine.svelte';
	import ErrorPanel from './ErrorPanel.svelte';
	import Skeleton from './Skeleton.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * What a place shows while its data is on the way, when it did not come,
	 * when there is none, and when it is there: one order everywhere.
	 * A failure wins over everything; no `value` yet is waiting; an empty
	 * list is empty; anything else goes to `children`.
	 * `small` is the same in one line, for a card, a dialog or a side list.
	 */
	let {
		value,
		error,
		onretry,
		isEmpty = (v) => Array.isArray(v) && v.length === 0,
		emptyTitle = KIT.emptyTitle,
		emptyText,
		emptyIcon,
		emptyAction,
		lines = 4,
		small = false,
		children
	}: {
		/** What was loaded; `null` or `undefined` until it is here. */
		value: T | null | undefined;
		/** Why it did not come, in the reader's language; empty when nothing failed. */
		error?: string | null;
		onretry?: () => void | Promise<void>;
		/** When a loaded value counts as nothing. By itself: an empty list. */
		isEmpty?: (value: T) => boolean;
		emptyTitle?: string;
		/** Why it is empty, or what fills it. */
		emptyText?: string;
		emptyIcon?: string;
		/** The one thing to do about it. */
		emptyAction?: Snippet;
		/** How many bars stand in for the content while waiting. */
		lines?: number;
		small?: boolean;
		children?: Snippet<[T]>;
	} = $props();
</script>

{#if error}
	{#if small}<ErrorLine message={error} {onretry} />{:else}<ErrorPanel message={error} {onretry} />{/if}
{:else if value === null || value === undefined}
	<div aria-busy="true" data-state="waiting">
		<p class="kit-visually-hidden">{KIT.loading}</p>
		<Skeleton lines={small ? 1 : lines} />
	</div>
{:else if isEmpty(value)}
	{#if small}
		<div class="none" data-state="empty">
			<p>{emptyTitle}</p>
			{#if emptyText}<p>{emptyText}</p>{/if}
			{@render emptyAction?.()}
		</div>
	{:else}
		<EmptyState title={emptyTitle} text={emptyText} icon={emptyIcon} action={emptyAction} />
	{/if}
{:else}
	{@render children?.(value)}
{/if}

<style>
	.none {
		color: var(--color-text-muted);
	}
	.none p {
		margin: 0;
	}
</style>
