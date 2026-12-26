<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { movedTo } from '$lib/messages/pagePreview';
	import { UI } from '$lib/messages/ui';
	import BlockCard from './BlockCard.svelte';
	import SavePiece from './SavePiece.svelte';
	import { dropIndex, reorder } from './reorder';
	import { isContainer, type Block, type OutlineCx } from './outline';

	/**
	 * One parent's blocks in the page editor (UI primitives stage 5b-2): a
	 * section's, or a container's at any depth. Each block is a card with
	 * up, down, drag and remove as before; a card may move into the container
	 * just above it or out of the one it is in; a container's card lists its
	 * own blocks. With the page builder on, cards can be selected and
	 * side-by-side selections put into a new stack, grid or box (a `wrap` the
	 * editor sends itself, through the page journal).
	 */
	let {
		cx,
		list = $bindable(),
		prefix,
		ptr,
		parentType,
		outward
	}: {
		cx: OutlineCx;
		/** The blocks this outline lists, edited in place. */
		list: Block[];
		/** A card's prefix is `<prefix>-<index>`. */
		prefix: string;
		/** A card's pointer is `<ptr>/<index>`. */
		ptr: string;
		/** The type of the container whose blocks these are; absent for a section's. */
		parentType?: string;
		/** Puts a block after the container this list is in; absent at a section's top level. */
		outward?: (b: Block) => void;
	} = $props();

	const defOf = (b: Block | undefined) => (b ? cx.defs.find((d) => d.type === b.type) : undefined);
	const nameOf = (b: Block) => defOf(b)?.label ?? b.type;
	const at = (id: string) => list.findIndex((b) => b.id === id);

	function put(from: number, to: number) {
		if (to < 0 || to >= list.length || from === to) return;
		const name = nameOf(list[from]);
		list.splice(0, list.length, ...reorder(list, from, to));
		cx.announce(movedTo(name, faDigits(to + 1)));
	}

	/** Dragging by the handle: the pointer's height over this list's cards decides the place. */
	function drag(e: PointerEvent, j: number) {
		if (e.button > 0) return;
		const card = (e.currentTarget as HTMLElement).closest('.block');
		const els = () => [...(card?.parentElement?.querySelectorAll<HTMLElement>(':scope > .block') ?? [])];
		let target = j;
		const over = (ev: PointerEvent) => {
			target = Math.min(dropIndex(els().map((b) => b.getBoundingClientRect()), ev.clientY), els().length - 1);
			els().forEach((b, n) => b.toggleAttribute('data-drop', n === target && target !== j));
		};
		const end = (ev: PointerEvent) => {
			window.removeEventListener('pointermove', over);
			window.removeEventListener('pointerup', end);
			window.removeEventListener('pointercancel', end);
			els().forEach((b) => b.removeAttribute('data-drop'));
			if (ev.type === 'pointerup') put(j, target);
		};
		window.addEventListener('pointermove', over);
		window.addEventListener('pointerup', end);
		window.addEventListener('pointercancel', end);
	}

	function into(j: number) {
		const holder = list[j - 1];
		const [b] = list.splice(j, 1);
		(holder.children ??= []).push(b);
	}
	function out(j: number) {
		const [b] = list.splice(j, 1);
		outward!(b);
	}
	function unwrap(j: number) {
		const b = list[j];
		list.splice(j, 1, ...(b.children ?? []));
		cx.journal?.record({ op: 'unwrap', id: b.id });
	}

	/** Selected cards of this list, in its order. */
	let picked = $state<string[]>([]);
	const selection = $derived(list.filter((b) => picked.includes(b.id)).map((b) => b.id));
	const sideBySide = $derived(selection.length > 0 && selection.every((id, n) => list[at(selection[0]) + n]?.id === id));
	const containers = $derived(cx.defs.filter(isContainer));
	function select(id: string, on: boolean) {
		picked = on ? [...picked, id] : picked.filter((p) => p !== id);
	}
	function wrap(type: string) {
		if (!sideBySide) return;
		const ids = [...selection];
		const k = at(ids[0]);
		const id = cx.newId();
		const inside = list.splice(k, ids.length);
		list.splice(k, 0, { id, type, props: {}, children: inside });
		cx.journal?.record({ op: 'wrap', ids, node: { id, type, props: {} } });
		picked = [];
	}

	/** «ذخیره به‌عنوان قطعه» (stage 5c-2): one selected block that is not a piece itself. */
	const one = $derived(selection.length === 1 ? list[at(selection[0])] : undefined);
	const savable = $derived(cx.builder && one !== undefined && one.version === undefined);
	let saving = $state(false);
	function saved(instance: Block) {
		const k = at(instance.id);
		if (k >= 0) list.splice(k, 1, instance);
		picked = [];
		cx.announce(UI.pieceSaved);
		void cx.refreshPieces();
	}
</script>

{#each list as block, j (block.id)}
	<BlockCard
		{cx}
		bind:block={list[j]}
		prefix="{prefix}-{j}"
		ptr="{ptr}/{j}"
		{parentType}
		first={j === 0}
		last={j === list.length - 1}
		selected={picked.includes(block.id)}
		onselect={(on) => select(block.id, on)}
		onmove={(by) => put(j, j + by)}
		ondrag={(e) => drag(e, j)}
		onremove={() => list.splice(j, 1)}
		oninto={isContainer(defOf(list[j - 1])) ? () => into(j) : undefined}
		onout={outward ? () => out(j) : undefined}
		onunwrap={() => unwrap(j)}
		after={(b) => list.splice(at(block.id) + 1, 0, b)}
	/>
{/each}
{#if savable && one}
	<div class="wrap">
		<Button onclick={() => (saving = true)}>{UI.saveAsPiece}</Button>
	</div>
	{#if saving}<SavePiece bind:open={saving} block={one} defs={cx.defs} idPrefix="{prefix}-piece" onsaved={saved} />{/if}
{/if}
{#if cx.builder && sideBySide && containers.length}
	<div class="wrap" role="group" aria-label={UI.wrapIn}>
		<span>{UI.wrapIn}</span>
		{#each containers as c (c.type)}
			<Button onclick={() => wrap(c.type)}>{c.label}</Button>
		{/each}
	</div>
{/if}

<style>
	.wrap {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		margin-block-end: var(--space-gap-inline);
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
</style>
