<script lang="ts">
	import Badge from '$lib/components/Badge.svelte';
	import Toggle from '$lib/components/Toggle.svelte';
	import { UI } from '$lib/messages/ui';

	/**
	 * A schema boolean as the kit's switch, with its state in words beside it
	 * («بله» / «خیر»): the thumb's side alone is ambiguous in RTL. The switch
	 * itself announces checked/unchecked, so the words are for sighted readers.
	 */
	let {
		id,
		label,
		value = $bindable(false),
		error
	}: { id: string; label: string; value: boolean; error?: string } = $props();
</script>

<div class="bool">
	<div class="row">
		<Toggle {id} {label} bind:checked={value} />
		<span aria-hidden="true" data-state={value ? 'on' : 'off'}>
			<Badge tone={value ? 'success' : 'neutral'}>{value ? UI.yes : UI.no}</Badge>
		</span>
	</div>
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</div>

<style>
	.bool {
		margin-block-end: var(--space-gap-stack);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-gap-inline);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
