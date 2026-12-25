<script lang="ts">
	import { segments } from './text';

	/** Text as proposed: line breaks kept, direction controls marked, numbers left to right. */
	let { text }: { text: string } = $props();
</script>

<span class="plain"
	>{#each segments(text) as s, i (i)}{#if s.kind === 'plain'}{s.text}{:else if s.kind === 'number'}<bdi dir="ltr">{s.text}</bdi>{:else}<bdi
				class="mark"
				dir="ltr">⟨{s.text}⟩</bdi
			>{/if}{/each}</span
>

<style>
	.plain {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.mark {
		font-family: var(--font-family-mono);
		color: var(--color-state-warning);
	}
</style>
