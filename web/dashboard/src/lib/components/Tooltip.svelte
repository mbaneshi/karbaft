<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Tooltip } from 'bits-ui';

	/**
	 * A short hint on hover and keyboard focus (Bits UI). Never the only
	 * place for information: touch users may not see it. `children` receives
	 * the props to spread on the trigger element.
	 */
	let {
		text,
		side = 'top',
		children
	}: { text: string; side?: 'top' | 'right' | 'bottom' | 'left'; children: Snippet<[Record<string, unknown>]> } = $props();
</script>

<Tooltip.Provider delayDuration={300}>
	<Tooltip.Root>
		<Tooltip.Trigger>
			{#snippet child({ props })}{@render children(props)}{/snippet}
		</Tooltip.Trigger>
		<Tooltip.Portal>
			<Tooltip.Content class="kit-tooltip" {side} sideOffset={6}>{text}</Tooltip.Content>
		</Tooltip.Portal>
	</Tooltip.Root>
</Tooltip.Provider>
