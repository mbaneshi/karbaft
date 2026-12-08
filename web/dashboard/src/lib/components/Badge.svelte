<script lang="ts">
	import type { Snippet } from 'svelte';

	type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';
	let { tone = 'neutral', children }: { tone?: Tone; children: Snippet } = $props();
</script>

<span class="badge {tone}">{@render children()}</span>

<style>
	.badge {
		--tone: var(--kit-color-text-muted);
		display: inline-flex;
		align-items: center;
		padding: 0.1rem 0.6rem;
		border-radius: var(--kit-radius-pill);
		font-size: var(--kit-font-size-sm);
		font-weight: 600;
		line-height: 1.6;
		color: color-mix(in srgb, var(--tone) 85%, var(--color-text-default));
		background: color-mix(in srgb, var(--tone) 13%, var(--color-surface-raised));
		border: 1px solid color-mix(in srgb, var(--tone) 35%, var(--color-surface-raised));
		white-space: nowrap;
	}
	.info {
		--tone: var(--kit-color-state-info);
	}
	.success {
		--tone: var(--color-state-success);
	}
	.warning {
		--tone: var(--kit-color-state-warning);
	}
	.danger {
		--tone: var(--color-state-danger);
	}
</style>
