<script lang="ts">
	import Icon from './Icon.svelte';
	import { toasts } from './toast.svelte';
	import { KIT } from '$lib/messages/kit';
</script>

<!-- Polite live region; errors are announced assertively through role="alert" on the item. -->
<section class="toaster" aria-label={KIT.notifications} aria-live="polite">
	{#each toasts.items as t (t.id)}
		<div class="toast {t.tone}" role={t.tone === 'danger' ? 'alert' : 'status'}>
			<p>{t.text}</p>
			<button type="button" class="kit-icon-btn" aria-label={KIT.close} onclick={() => toasts.dismiss(t.id)}><Icon name="close" size={18} /></button>
		</div>
	{/each}
</section>

<style>
	.toaster {
		position: fixed;
		z-index: var(--kit-z-toast);
		inset-block-end: 1rem;
		inset-inline-start: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		inline-size: min(24rem, calc(100vw - 2rem));
		pointer-events: none;
	}
	.toast {
		--tone: var(--kit-color-state-info);
		pointer-events: auto;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding-inline-start: 1rem;
		background: var(--color-surface-raised);
		color: var(--color-text-default);
		border: 1px solid var(--color-border-default);
		border-inline-start: 4px solid var(--tone);
		border-radius: var(--radius-control);
		box-shadow: var(--kit-shadow-overlay);
	}
	.success {
		--tone: var(--color-state-success);
	}
	.danger {
		--tone: var(--color-state-danger);
	}
	p {
		margin: 0;
		padding-block: 0.6rem;
	}
</style>
