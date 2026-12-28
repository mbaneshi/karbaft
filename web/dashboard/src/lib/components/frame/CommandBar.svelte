<script lang="ts">
	import { tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { Dialog } from 'bits-ui';
	import Icon from '../Icon.svelte';
	import type { MenuSection } from '$lib/menu';
	import { COMMANDS } from '$lib/messages/commands';
	import { buildCommands, matchCommands, type Command } from './commands';

	/** Ctrl/⌘K: type a few letters and go to any screen the menu shows. */
	let { sections, base }: { sections: MenuSection[]; base: string } = $props();

	let open = $state(false);
	let query = $state('');
	let active = $state(0);

	const found = $derived(matchCommands(buildCommands(sections), query));
	const uid = $props.id();

	function show(next: boolean) {
		open = next;
		query = '';
		active = 0;
	}

	function shortcut(e: KeyboardEvent) {
		// `code` is the physical key, so it works on a Persian layout too.
		if (e.code !== 'KeyK' || !(e.ctrlKey || e.metaKey) || e.isComposing) return;
		// Never on top of another dialog: leaving it could drop what was typed there.
		// One that is closing no longer counts, this search included: Esc then Ctrl+K opens it again.
		if (!open && document.querySelector('[role="dialog"]:not([data-state="closed"])')) return;
		e.preventDefault();
		show(!open);
	}

	function go(c: Command | undefined) {
		if (!c) return;
		show(false);
		void goto(`${base}${c.href}`);
	}

	function keys(e: KeyboardEvent) {
		if (e.isComposing) return;
		if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
			e.preventDefault();
			const step = e.key === 'ArrowDown' ? 1 : -1;
			active = found.length ? (active + step + found.length) % found.length : 0;
			void tick().then(() => document.getElementById(`${uid}-${active}`)?.scrollIntoView?.({ block: 'nearest' }));
		} else if (e.key === 'Enter') {
			e.preventDefault();
			go(found[active]);
		}
	}
</script>

<svelte:window onkeydown={shortcut} />

<button type="button" class="kit-icon-btn opener" title={COMMANDS.hint} aria-keyshortcuts="Control+K Meta+K" onclick={() => show(true)}>
	<Icon name="search" />
	<span class="ask">{COMMANDS.open}</span>
	<kbd dir="ltr">Ctrl K</kbd>
</button>

<Dialog.Root bind:open={() => open, show}>
	<Dialog.Portal>
		<Dialog.Overlay class="kit-scrim" />
		<Dialog.Content class="kit-dialog">
			<Dialog.Title class="kit-visually-hidden">{COMMANDS.open}</Dialog.Title>
			<input
				class="box"
				type="text"
				role="combobox"
				aria-expanded="true"
				aria-controls="{uid}-list"
				aria-activedescendant={found[active] ? `${uid}-${active}` : undefined}
				aria-label={COMMANDS.open}
				placeholder={COMMANDS.placeholder}
				autocomplete="off"
				bind:value={query}
				oninput={() => (active = 0)}
				onkeydown={keys}
			/>
			<ul id="{uid}-list" role="listbox" aria-label={COMMANDS.results}>
				{#each found as c, i (c.href)}
					<li id="{uid}-{i}" role="option" aria-selected={i === active}>
						<button type="button" tabindex="-1" onclick={() => go(c)} onpointerenter={() => (active = i)}>
							<span>{c.label}</span><span class="section">{c.section}</span>
						</button>
					</li>
				{/each}
			</ul>
			{#if !found.length}<p class="none">{COMMANDS.none}</p>{/if}
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>

<style>
	/* A phone shows the icon alone; the words stay for a screen reader. */
	@media (max-width: 47.99rem) {
		.ask {
			position: absolute;
			clip-path: inset(50%);
		}
		kbd {
			display: none;
		}
	}
	/* A wide window has room for a search field's look, with its keys. */
	@media (min-width: 48rem) {
		.opener {
			display: inline-flex;
			align-items: center;
			gap: var(--space-gap-inline);
			inline-size: 16rem;
			padding-inline: 0.75rem 0.5rem;
			border: 1px solid var(--color-border-default);
			background: var(--color-surface-page);
			color: var(--color-text-muted);
			font: inherit;
		}
		.ask {
			flex: 1;
			text-align: start;
		}
		kbd {
			padding-inline: 0.4rem;
			border: 1px solid var(--color-border-default);
			border-radius: var(--radius-control);
			font: inherit;
			font-size: var(--font-size-sm);
		}
	}
	.box {
		inline-size: 100%;
		min-block-size: var(--size-touch);
		padding-inline: 0.75rem;
		font: inherit;
		color: inherit;
		background: var(--color-surface-page);
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-control);
	}
	.box:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	ul {
		list-style: none;
		margin: var(--space-gap-inline) 0 0;
		padding: 0;
		max-block-size: 50vh;
		overflow-y: auto;
	}
	li button {
		display: flex;
		justify-content: space-between;
		gap: var(--space-gap-stack);
		inline-size: 100%;
		min-block-size: var(--size-touch);
		align-items: center;
		padding-inline: 0.75rem;
		font: inherit;
		color: inherit;
		background: none;
		border: 0;
		border-radius: var(--radius-control);
		cursor: pointer;
	}
	li[aria-selected='true'] button {
		background: var(--color-surface-selected);
	}
	.section,
	.none {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
