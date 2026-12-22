<script lang="ts">
	import { tick } from 'svelte';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { itemMoved, UI } from '$lib/messages/ui';
	import { under } from '$lib/pointers';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { Errors, ObjectSchema } from '$lib/types';
	import { dropIndex, reorder } from './reorder';

	/**
	 * A list of objects, each edited by the generated form of its schema. The
	 * order is part of the value (the first photo of a product is the one a
	 * card shows), so a list of two or more can be put in order: by dragging
	 * the handle, or from the keyboard with «بردن به بالا» and «بردن به پایین».
	 * Every move is announced.
	 */
	let {
		id,
		label,
		itemSchema,
		value = $bindable([]),
		errorCodes = {},
		error,
		hint
	}: {
		id: string;
		label: string;
		itemSchema: ObjectSchema;
		value: Record<string, unknown>[];
		/** Pointers relative to the list: `/0/title`. */
		errorCodes?: Errors;
		error?: string;
		/** The field's `x-hint`, shown under the label. */
		hint?: string;
	} = $props();

	/**
	 * One key per item, moved with it, so a moved item keeps its form (and
	 * the button that moved it keeps focus). Items carry no id of their own.
	 */
	let serial = 0;
	let keys = $state<number[]>([]);
	$effect.pre(() => {
		const n = (value ?? []).length;
		if (keys.length !== n) keys = Array.from({ length: n }, (_, i) => keys[i] ?? serial++);
	});

	let said = $state('');
	let list = $state<HTMLElement>();
	const cards = () => [...(list?.querySelectorAll<HTMLElement>(':scope > .item') ?? [])];

	async function move(from: number, to: number, focus?: 'up' | 'down') {
		if (to < 0 || to >= value.length || from === to) return;
		keys = reorder(keys, from, to);
		value.splice(0, value.length, ...reorder(value, from, to));
		said = itemMoved(faDigits(from + 1), faDigits(to + 1));
		if (!focus) return;
		// The pressed button moved with its item; at an end of the list it is disabled, so its twin takes focus.
		await tick();
		const card = cards()[to];
		const same = card?.querySelector<HTMLButtonElement>(`[data-move="${focus}"]`);
		(same && !same.disabled ? same : card?.querySelector<HTMLButtonElement>('[data-move]:not(:disabled)'))?.focus();
	}

	function add() {
		keys.push(serial++);
		value.push({});
	}

	function remove(i: number) {
		keys.splice(i, 1);
		value.splice(i, 1);
	}

	/** Dragging by the handle: the pointer's height over the items decides the place. */
	function drag(e: PointerEvent, i: number) {
		if (e.button > 0) return;
		let target = i;
		const over = (ev: PointerEvent) => {
			const els = cards();
			target = Math.min(dropIndex(els.map((c) => c.getBoundingClientRect()), ev.clientY), els.length - 1);
			els.forEach((c, n) => c.toggleAttribute('data-drop', n === target && target !== i));
		};
		const end = (ev: PointerEvent) => {
			window.removeEventListener('pointermove', over);
			window.removeEventListener('pointerup', end);
			window.removeEventListener('pointercancel', end);
			cards().forEach((c) => c.removeAttribute('data-drop'));
			if (ev.type === 'pointerup') void move(i, target);
		};
		window.addEventListener('pointermove', over);
		window.addEventListener('pointerup', end);
		window.addEventListener('pointercancel', end);
	}
</script>

<fieldset class="items">
	<legend id="{id}-l">{label}</legend>
	{#if hint}<p class="hint">{hint}</p>{/if}
	<div class="list" bind:this={list}>
		{#each keys as key, i (key)}
			{@const name = `${label} ${faDigits(i + 1)}`}
			<div class="item" role="group" aria-label={name}>
				<SchemaForm bare idPrefix="{id}-{key}-" schema={itemSchema} bind:value={value[i]} errorCodes={under(errorCodes, `/${i}`)} />
				<div class="tools">
					{#if keys.length > 1}
						<span class="order">
							<button type="button" class="grip" aria-label="{UI.drag}: {name}" title={UI.drag} onpointerdown={(e) => drag(e, i)}>⠿</button>
							<Button
								variant="quiet"
								icon="arrow-up"
								data-move="up"
								aria-label="{UI.moveUp}: {name}"
								title={UI.moveUp}
								disabled={i === 0}
								onclick={() => move(i, i - 1, 'up')}
							/>
							<Button
								variant="quiet"
								icon="arrow-down"
								data-move="down"
								aria-label="{UI.moveDown}: {name}"
								title={UI.moveDown}
								disabled={i === keys.length - 1}
								onclick={() => move(i, i + 1, 'down')}
							/>
						</span>
					{/if}
					<Button variant="quiet" onclick={() => remove(i)}>{UI.removeItem}</Button>
				</div>
			</div>
		{/each}
	</div>
	<div><Button id={value.length ? undefined : id} icon="plus" onclick={add}>{UI.addItem}</Button></div>
	<p class="kit-visually-hidden" aria-live="polite">{said}</p>
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</fieldset>

<style>
	.items {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: var(--space-gap-inline);
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.hint {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.list {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	.list:empty {
		display: none;
	}
	.item {
		padding: var(--space-inset-card);
		padding-block-end: 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	/* The place the dragged item will land on. */
	.item:global([data-drop]) {
		outline: 2px dashed var(--color-text-brand);
		outline-offset: 2px;
	}
	.tools {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.25rem;
	}
	.order {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}
	/* Alone in its row (a list of one), «حذف مورد» stays at the end, as before. */
	.tools > :global(:only-child) {
		margin-inline-start: auto;
	}
	.grip {
		min-block-size: var(--size-touch);
		min-inline-size: var(--size-touch);
		font: inherit;
		font-size: var(--font-size-lg);
		color: var(--color-text-muted);
		background: none;
		border: 0;
		border-radius: var(--radius-control);
		cursor: grab;
		touch-action: none;
	}
	.grip:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
