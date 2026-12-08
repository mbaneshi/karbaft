<script lang="ts">
	import { base } from '$app/paths';
	import { PageHeader } from '$lib/components';
	import { CATALOG } from '$lib/components/catalog';
	import Gate from './Gate.svelte';
</script>

<Gate>
	<PageHeader title="فهرست اجزا" description="هر جزء از توصیف خودش ساخته می‌شود: ویژگی‌ها، شکل داده، رفتار در گوشی و نمونه‌ها." />
	<ul class="entries">
		{#each CATALOG as e (e.id)}
			<li>
				<a href="{base}/dev-kit/catalog/{e.id}">{e.title}</a>
				<span class="meta" dir="ltr">{e.id} · v{e.version}{e.data ? ` · ${e.data.shape}` : ''}</span>
			</li>
		{/each}
	</ul>
</Gate>

<style>
	.entries {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		gap: var(--space-gap-inline);
	}
	li {
		display: flex;
		flex-direction: column;
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	a {
		display: flex;
		align-items: center;
		min-block-size: var(--kit-size-touch);
		padding: 0.5rem var(--space-inset-card) 0;
		font-weight: 700;
		color: var(--color-text-brand);
	}
	a:focus-visible {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.meta {
		padding: 0 var(--space-inset-card) 0.75rem;
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
		text-align: end;
	}
</style>
