<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';
	import Icon from './Icon.svelte';
	import { KIT } from '$lib/messages/kit';

	type Variant = 'primary' | 'secondary' | 'quiet' | 'danger';
	let {
		variant = 'secondary',
		loading = false,
		disabled = false,
		icon,
		type = 'button',
		children,
		...rest
	}: HTMLButtonAttributes & { variant?: Variant; loading?: boolean; icon?: string; children?: Snippet } = $props();

	/**
	 * While it is loading the button stays focusable: the browser takes the
	 * focus away from a natively disabled one, and a keyboard user is back at
	 * the top of the page. So a press is stopped here instead, before any
	 * other listener and before the form is sent (Enter in a field presses
	 * the form's submit button, so that is stopped too).
	 */
	function stopWhileLoading(e: MouseEvent) {
		if (!loading) return;
		e.preventDefault();
		e.stopImmediatePropagation();
	}
</script>

<button
	{...rest}
	{type}
	class="btn {variant}"
	disabled={disabled && !loading}
	aria-disabled={loading || undefined}
	aria-busy={loading || undefined}
	onclickcapture={stopWhileLoading}
>
	{#if loading}
		<span class="spinner" aria-hidden="true"></span><span class="kit-visually-hidden">{KIT.loading}</span>
	{:else if icon}
		<Icon name={icon} />
	{/if}
	{@render children?.()}
</button>

<style>
	.btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-gap-inline);
		min-block-size: var(--size-touch);
		min-inline-size: var(--size-touch);
		padding-inline: 1rem;
		border-radius: var(--radius-control);
		border: 1px solid transparent;
		font: inherit;
		font-size: var(--font-size-md);
		line-height: 1.2;
		cursor: pointer;
		transition: background var(--motion-fast), border-color var(--motion-fast);
	}
	.btn:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.btn:disabled {
		cursor: not-allowed;
		opacity: 0.6;
	}
	.btn[aria-busy='true'] {
		cursor: progress;
		opacity: 0.85;
	}
	.primary {
		background: var(--color-surface-inverse);
		color: var(--color-text-on-inverse);
	}
	.primary:hover:not(:disabled, [aria-busy='true']) {
		background: color-mix(in srgb, var(--color-surface-inverse) 88%, var(--color-text-default));
	}
	.secondary {
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		border-color: var(--color-border-default);
	}
	.secondary:hover:not(:disabled, [aria-busy='true']),
	.quiet:hover:not(:disabled, [aria-busy='true']) {
		background: var(--color-surface-hover);
	}
	.quiet {
		background: transparent;
		color: var(--color-text-brand);
		padding-inline: 0.75rem;
	}
	.danger {
		background: var(--color-state-danger);
		color: var(--color-text-on-state);
	}
	.danger:hover:not(:disabled, [aria-busy='true']) {
		background: color-mix(in srgb, var(--color-state-danger) 88%, var(--color-text-default));
	}
	.spinner {
		inline-size: 1em;
		block-size: 1em;
		border-radius: 50%;
		border: 2px solid currentColor;
		border-inline-end-color: transparent;
		animation: spin 0.8s linear infinite;
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.spinner {
			animation-duration: 2.4s;
		}
	}
</style>
