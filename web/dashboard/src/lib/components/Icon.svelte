<script lang="ts">
	import { ICONS } from './icons';

	let { name, size = 20, label }: { name: string; size?: number; label?: string } = $props();
	const d = $derived(ICONS[name]);
</script>

{#if d}
	<svg
		class="icon"
		width={size}
		height={size}
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="1.8"
		stroke-linecap="round"
		stroke-linejoin="round"
		role={label ? 'img' : undefined}
		aria-label={label}
		aria-hidden={label ? undefined : 'true'}
		focusable="false"><path {d} /></svg
	>
{/if}

<style>
	.icon {
		flex: none;
		display: block;
	}
</style>
