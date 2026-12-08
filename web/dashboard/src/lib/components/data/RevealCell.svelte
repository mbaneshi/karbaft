<script lang="ts">
	import type { ColumnKind } from '$lib/api/daftar';
	import { KIT_DATA } from '$lib/messages/kit-data';
	import { valueText } from './format';

	/**
	 * The reveal affordance for one masked cell. The screen passes `reveal`,
	 * which calls `POST /v1/daftar/reveal` (permission and audit stay on the
	 * server); the value is shown only after that call succeeds and is never
	 * kept beyond this cell.
	 */
	let { label, kind = 'text', reveal }: { label: string; kind?: ColumnKind; reveal: () => Promise<unknown> } = $props();

	let phase = $state<'masked' | 'busy' | 'shown' | 'failed'>('masked');
	let value = $state<unknown>(null);

	async function go() {
		phase = 'busy';
		try {
			value = await reveal();
			phase = 'shown';
		} catch {
			phase = 'failed';
		}
	}
</script>

{#if phase === 'shown'}
	<bdi class="value">{valueText(value, kind)}</bdi>
{:else}
	<button type="button" class="reveal" aria-label={KIT_DATA.revealOf(label)} aria-busy={phase === 'busy' || undefined} disabled={phase === 'busy'} onclick={go}>
		{KIT_DATA.reveal}
	</button>
	{#if phase === 'failed'}<span class="failed" role="alert">{KIT_DATA.revealFailed}</span>{/if}
{/if}

<style>
	.reveal {
		min-block-size: var(--kit-size-touch);
		min-inline-size: var(--kit-size-touch);
		padding-inline: 0.6rem;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--color-text-brand);
		font: inherit;
		text-decoration: underline;
		cursor: pointer;
	}
	.reveal:hover {
		background: var(--kit-color-surface-hover);
	}
	.reveal:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	.failed {
		color: var(--color-phase-danger);
	}
</style>
