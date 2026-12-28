<script lang="ts">
	import { untrack } from 'svelte';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { fieldMessage } from '$lib/messages';
	import { backdropStyle } from './backdrop';
	import { UI } from '$lib/messages/ui';
	import { under } from '$lib/pointers';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import BlockPicker from './BlockPicker.svelte';
	import LessonHint from './LessonHint.svelte';
	import StyleFields from './StyleFields.svelte';
	import BindFields from './BindFields.svelte';
	import ActionFields from './ActionFields.svelte';
	import Outline from './Outline.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import ChangesetCard from '$lib/ChangesetCard.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { adoptPiece } from '$lib/api/compositions';
	import { problemMessage } from '$lib/messages';
	import { instanceOf, SLOT } from './pieces';
	import { isContainer, pieceOf, twinOf, type Block, type OutlineCx } from './outline';
	import type { BlockDef, ChangesetView, SlotDecl } from '$lib/types';

	/**
	 * One block of the page editor (moved from `Blocks.svelte`, UI primitives
	 * stage 5b-2): its tools, layouts, fields, style, data and action. A
	 * container also lists its own blocks (a nested `Outline`), with a picker
	 * and «برداشتن کادر». With the page builder off and no container on the
	 * page, it draws exactly what the editor drew before (decision B17).
	 */
	let {
		cx,
		block = $bindable(),
		prefix,
		ptr,
		first,
		last,
		selected = false,
		onselect,
		onmove,
		ondrag,
		onremove,
		oninto,
		onout,
		onunwrap,
		after
	}: {
		cx: OutlineCx;
		block: Block;
		/** Ids and names of its fields: `f-doc-0-1`, then `-2` per depth. */
		prefix: string;
		/** Its pointer in the doc: `/sections/0/blocks/1/children/2`. */
		ptr: string;
		first: boolean;
		last: boolean;
		selected?: boolean;
		onselect: (on: boolean) => void;
		onmove: (by: -1 | 1) => void;
		ondrag: (e: PointerEvent) => void;
		onremove: () => void;
		/** Into the container just above it; absent when that is not a container. */
		oninto?: () => void;
		/** Out of the container it is in; absent at a section's top level. */
		onout?: () => void;
		onunwrap: () => void;
		/** Puts a block right after this one, in the same list (a child moved out of it). */
		after: (b: Block) => void;
	} = $props();

	/** A piece instance's entry at its pinned version (stage 5c-2); absent on any other block. */
	const piece = $derived(block.version !== undefined ? pieceOf(cx, block.type, block.version) : undefined);
	const def = $derived(piece ?? cx.defs.find((d) => d.type === block.type));
	const container = $derived(isContainer(def));
	/** A heading's card names its level: «تیتر ۲». */
	const title = $derived.by(() => {
		const name = def?.label ?? block.type;
		if (block.version !== undefined) return `${name} · ${UI.versionWord} ${faDigits(block.version)}`;
		return block.type === 'heading' ? `${name} ${faDigits(Number(block.props.level ?? 2))}` : name;
	});
	/** A type's own form where it has one (a container; a text node with a size), else every block's. */
	const styleSchema = $derived(cx.field['x-style']?.[block.type] ?? cx.field['x-style']?.block);
	/** Entrance and hover (UI primitives stage 6a): every page block's own fold; absent on an older server. */
	const motionSchema = $derived(cx.field['x-style']?.motion);
	/** Kind `place` (span, span_rows, stay): where a block stands in its parent; one fold for every member and every block (stay works in a section too), absent on an older server. */
	const placeSchema = $derived(cx.field['x-style']?.place);

	/** Stored keys the server keeps but offers no control for: shown as kept, removable. */
	const keptKeys = $derived(cx.field['x-style-kept'] ?? []);
	const kept = $derived(keptKeys.filter((k) => block.style?.[k] !== undefined));

	/**
	 * A stored style key the forms this card holds do not offer, or a value
	 * that is none of its steps: a later version wrote it, and this one
	 * drops it at the next save.
	 */
	const unread = $derived.by(() => {
		if (!styleSchema) return false;
		const known = { ...(styleSchema.properties ?? {}), ...(motionSchema?.properties ?? {}), ...(placeSchema?.properties ?? {}) };
		return Object.entries(block.style ?? {}).some(([k, v]) => {
			const f = known[k];
			if (!f) return !keptKeys.includes(k);
			return typeof v === 'string' && Array.isArray(f.enum) && !f.enum.includes(v);
		});
	});

	function blockWrite(k: string, v: unknown) {
		const style = { ...(block.style ?? {}) };
		if (v === undefined) delete style[k];
		else style[k] = v;
		if (Object.keys(style).length) block.style = style;
		else delete block.style;
	}
	// A picture put behind a box: the inverse surface and a scrim are set here, so the page is valid.
	let styleRev = $state(0);
	$effect(() => {
		const patch = backdropStyle(block.type, block.props, block.style);
		const keys = Object.keys(patch);
		if (!keys.length) return;
		untrack(() => {
			for (const k of keys) blockWrite(k, patch[k]);
			styleRev += 1;
		});
	});
	function bindWrite(bind: Record<string, unknown> | undefined) {
		if (bind) block.bind = bind;
		else delete block.bind;
	}
	function onWrite(on: Record<string, unknown> | undefined) {
		if (on) block.on = on;
		else delete block.on;
	}
	/** The public source a block that reads names, as the schema lists it. */
	const sourceOf = (d: BlockDef | undefined) => (cx.field['x-sources'] ?? []).find((s) => s.name === d?.reads?.source);
	function setVariant(d: BlockDef, v: string) {
		// The default layout is stored as no variant (v1 shape).
		if (v === d.variants?.[0]?.id) delete block.variant;
		else block.variant = v;
	}
	const blockError = (key: 'type' | 'id' | 'variant') => {
		const c = cx.errorCodes[`${ptr}/${key}`];
		return c ? fieldMessage(c) : undefined;
	};
	// A refused veil (`contrast.use.*`) stays said until the value it names is
	// taken; one click takes it.
	const veilCode = $derived(cx.errorCodes[`${ptr}/style/scrim`]);
	const veilRefused = $derived(
		!!veilCode?.startsWith('contrast.use.') &&
			!!block.props.backdrop &&
			!(veilCode === 'contrast.use.strong' && block.style?.scrim === 'strong')
	);
	function useStrongVeil() {
		blockWrite('scrim', 'strong');
		styleRev += 1;
	}
	function removePicture() {
		const { backdrop: _, ...props } = block.props;
		block.props = props;
		blockWrite('scrim', undefined);
		styleRev += 1;
	}
	// What a save says about the box itself, its looks, what it reads or does:
	// no field below shows these. A refused veil has its own alert.
	const boxErrors = $derived([
		...new Set(
			Object.entries(cx.errorCodes)
				.filter(([k]) => k === ptr || ['style', 'bind', 'on'].some((s) => `${k}/`.startsWith(`${ptr}/${s}/`)))
				.filter(([, c]) => !c.startsWith('contrast.use.'))
				.map(([, c]) => fieldMessage(c))
		)
	]);
	// A container's outline edits its list in place: an empty one gets its list first.
	$effect.pre(() => {
		if (container && !block.children) block.children = [];
	});
	function addInside(type: string) {
		if (!cx.grouped.some((g) => g.defs.some((d) => d.type === type))) return;
		const twin = twinOf(cx, type);
		(block.children ??= []).push(twin ? instanceOf(twin, () => cx.newId()) : { id: cx.newId(), type, props: {} });
	}

	// --- a piece instance (stage 5c-2) ---
	/** Every declared slot has its fill node, so its outline can edit the list in place. */
	$effect.pre(() => {
		for (const s of piece?.slots ?? []) {
			const kids = (block.children ??= []);
			const fill = kids.find((c) => c.type === SLOT && c.props.name === s.name);
			if (!fill) kids.push({ id: `${block.id}-${s.name}`.slice(0, 40), type: SLOT, props: { name: s.name }, children: [] });
			else if (!fill.children) fill.children = [];
		}
	});
	const slotOf = (fill: Block) => piece?.slots?.find((s) => s.name === fill.props.name);
	/** What a slot's picker offers: the types it accepts (`page`: any page block). */
	const slotGroups = (s: SlotDecl) =>
		cx.grouped
			.map((g) => ({ ...g, defs: g.defs.filter((d) => s.accepts.includes('page') || s.accepts.includes(d.type)) }))
			.filter((g) => g.defs.length);
	function addInSlot(fill: Block, s: SlotDecl, type: string) {
		const d = slotGroups(s).flatMap((g) => g.defs).find((x) => x.type === type);
		if (!d || (fill.children?.length ?? 0) >= s.max) return;
		(fill.children ??= []).push(d.version !== undefined ? instanceOf(d, () => cx.newId()) : { id: cx.newId(), type, props: {} });
	}
	const latest = $derived(block.version !== undefined ? pieceOf(cx, block.type) : undefined);
	const newer = $derived(latest?.version !== undefined && block.version !== undefined && latest.version > block.version ? latest.version : undefined);
	/** «فقط همین‌جا»: this use moves to the newest version when the page is saved. */
	function pinHere(version: number) {
		block.version = version;
		cx.journal?.record({ op: 'pin', id: block.id, version });
	}
	let adopted = $state<ChangesetView | null>(null);
	let adoptFailure = $state('');
	/** «همهٔ صفحه‌ها»: one changeset that moves every linked use, previewed page by page. */
	async function adoptAll(version: number) {
		adoptFailure = '';
		try {
			adopted = await adoptPiece(block.type, version);
		} catch (e) {
			adoptFailure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}
	// --- a twin (stage 5d): a block of a templated type, converted and back ---
	/** Offered on a template block whose type has a twin, with the page builder on. */
	const twin = $derived(block.version === undefined ? twinOf(cx, block.type) : undefined);
	/** A twin of a block: its type has a template, so pin 1 puts it back. */
	const twinned = $derived(block.version !== undefined && cx.twins.some((t) => t.type === block.type));
	/** «نسخهٔ چیدمانی»: a journalled pin, seen in the page preview, saved with the page. */
	function toTwin(version: number) {
		block.version = version;
		cx.journal?.record({ op: 'pin', id: block.id, version });
	}
	/** «بازگشت به قالب»: version 1 is the template, stored with no version. */
	function toTemplate() {
		delete block.version;
		cx.journal?.record({ op: 'pin', id: block.id, version: 1 });
	}
	let confirmDetach = $state(false);
	/** The card's own state, so a change to the block never shuts the fold again. */
	let more = $state(false);
	$effect(() => {
		if (blockError('variant')) more = true;
	});
	async function detach() {
		confirmDetach = false;
		await cx.actions?.detach(block.id);
	}
</script>

<div class="block" class:box={container} data-block={block.id} role="group" aria-label={def?.label ?? block.type}>
	<div class="head">
		<h3>{title}</h3>
	</div>
	{#each [blockError('type'), blockError('id'), blockError('variant'), ...boxErrors] as msg}
		{#if msg}<p class="error" role="alert">{msg}</p>{/if}
	{/each}
	{#if newer !== undefined}
		<div class="newer" role="group" aria-label={UI.newerVersion}>
			<span>{UI.newerVersion} ({UI.versionWord} {faDigits(newer)})</span>
			<Button onclick={() => pinHere(newer!)}>{UI.pinHere}</Button>
			<Button onclick={() => adoptAll(newer!)}>{UI.adoptAll}</Button>
		</div>
	{/if}
	{#if adoptFailure}<p class="error" role="alert">{adoptFailure}</p>{/if}
	{#if veilRefused && veilCode}
		<div class="newer" role="alert">
			<span class="error">{fieldMessage(veilCode)}</span>
			{#if veilCode === 'contrast.use.strong'}<Button onclick={useStrongVeil}>{UI.useStrongVeil}</Button>{/if}
			{#if veilCode === 'contrast.use.remove'}<Button onclick={removePicture}>{UI.removePicture}</Button>{/if}
		</div>
	{/if}
	{#if adopted}
		<ChangesetCard changeset={adopted} ondecided={(s) => s === 'approved' && void cx.actions?.reload()} />
	{/if}
	{#if def && !container}
		<SchemaForm bare idPrefix="{prefix}-" schema={def.schema} bind:value={block.props} errorCodes={under(cx.errorCodes, `${ptr}/props`)} />
	{/if}
	{#if block.type === 'box' && block.props.backdrop}
		<p class="note">{UI.backdropNote}</p>
	{/if}
	{#if unread}<p class="note">{UI.unreadStyle}</p>{/if}
	{#if kept.length}
		<div class="newer" role="group" aria-label={UI.blockPlace}>
			<span>{UI.keptPlace}</span>
			<Button onclick={() => kept.forEach((k) => blockWrite(k, undefined))}>{UI.removeKeptPlace}</Button>
		</div>
	{/if}
	{#if sourceOf(def)}
		<BindFields idPrefix="{prefix}-bind-" source={sourceOf(def)!} read={() => block.bind} write={(b) => bindWrite(b)} />
	{/if}
	{#if def?.acts}
		<ActionFields
			idPrefix="{prefix}-on-"
			actions={cx.field['x-actions'] ?? []}
			target={String(block.props[def.acts.target_prop] ?? '')}
			read={() => block.on}
			write={(o) => onWrite(o)}
		/>
	{/if}
	{#if piece}
		{#each block.children ?? [] as fill, k (fill.id)}
			{@const s = slotOf(fill)}
			{#if s && fill.children}
				<div class="inside" role="group" aria-label={s.label}>
					<h4>{s.label}</h4>
					<Outline {cx} bind:list={block.children![k].children!} prefix="{prefix}-{k}" ptr="{ptr}/children/{k}/children" />
					{#if fill.children.length < s.max}
						<BlockPicker groups={slotGroups(s)} where={s.label} label={UI.addInSlot} onpick={(t) => addInSlot(block.children![k], s, t)} />
					{/if}
				</div>
			{/if}
		{/each}
		{#if confirmDetach}
			<Dialog bind:open={confirmDetach} title={UI.detach}>
				<p>{UI.detachConfirm}</p>
				{#snippet actions()}
					<Button variant="primary" onclick={detach}>{UI.detachYes}</Button>
					<Button variant="quiet" onclick={() => (confirmDetach = false)}>{UI.cancel}</Button>
				{/snippet}
			</Dialog>
		{/if}
	{/if}
	{#if container}
		<div class="inside">
			{#if block.children}<Outline {cx} bind:list={block.children} {prefix} ptr="{ptr}/children" outward={after} />{/if}
			<BlockPicker groups={cx.grouped} where={title} label={UI.addInContainer} onpick={addInside} />
		</div>
	{/if}
	<!-- A block with an error in its looks opens this by itself. -->
	<details class="more" bind:open={more}>
		<summary>{container ? UI.containerMore : UI.blockMore}</summary>
		<div class="tools">
			{#if cx.builder}
				<label class="pick"><input type="checkbox" checked={selected} onchange={(e) => onselect(e.currentTarget.checked)} />{UI.select}</label>
			{/if}
			<button type="button" class="grip" aria-label={UI.drag} title={UI.drag} onpointerdown={ondrag}>⠿</button>
			<Button variant="quiet" icon="arrow-up" aria-label={UI.moveUp} title={UI.moveUp} onclick={() => onmove(-1)} disabled={first} />
			<Button variant="quiet" icon="arrow-down" aria-label={UI.moveDown} title={UI.moveDown} onclick={() => onmove(1)} disabled={last} />
			{#if oninto}<Button variant="quiet" onclick={oninto}>{UI.intoAbove}</Button>{/if}
			{#if onout}<Button variant="quiet" onclick={onout}>{UI.outOf}</Button>{/if}
			{#if container}<Button variant="quiet" onclick={onunwrap}>{UI.unwrap}</Button>{/if}
			{#if piece && cx.actions}<Button variant="quiet" onclick={() => (confirmDetach = true)}>{UI.detach}</Button>{/if}
			<Button variant="quiet" icon="trash" onclick={onremove}>{UI.removeBlock}</Button>
		</div>
	{#if def && (def.variants?.length ?? 0) > 1}
		<fieldset class="choice">
			<legend>{UI.blockVariant}</legend>
			<div class="layouts">
				{#each def.variants ?? [] as v (v.id)}
					<label class="layout">
						<input
							type="radio"
							name="{prefix}-variant"
							value={v.id}
							checked={(block.variant ?? def.variants?.[0]?.id) === v.id}
							onchange={() => setVariant(def, v.id)}
						/>
						<span class="layout-text">
							<span class="layout-name">{v.label}</span>
							{#if v.hint}<span class="layout-hint">{v.hint}</span>{/if}
						</span>
					</label>
				{/each}
			</div>
			<LessonHint id="ladder" />
		</fieldset>
	{/if}
	{#if def && container}
		<SchemaForm bare idPrefix="{prefix}-" schema={def.schema} bind:value={block.props} errorCodes={under(cx.errorCodes, `${ptr}/props`)} />
	{/if}
	{#if styleSchema}
		{#key styleRev}
			<StyleFields
				idPrefix="{prefix}-style-"
				label={container ? UI.containerStyle : UI.blockStyle}
				schema={styleSchema}
				read={(k) => block.style?.[k]}
				write={(k, v) => blockWrite(k, v)}
			/>
		{/key}
	{/if}
	{#if motionSchema}
		<StyleFields
			idPrefix="{prefix}-motion-"
			label={UI.blockMotion}
			schema={motionSchema}
			read={(k) => block.style?.[k]}
			write={(k, v) => blockWrite(k, v)}
		/>
	{/if}
	{#if placeSchema}
		<StyleFields
			idPrefix="{prefix}-place-"
			label={UI.blockPlace}
			schema={placeSchema}
			read={(k) => block.style?.[k]}
			write={(k, v) => blockWrite(k, v)}
		/>
	{/if}
	{#if twin?.version !== undefined}
		<div class="newer" role="group" aria-label={UI.toTwin}>
			<span>{UI.toTwinHint}</span>
			<Button onclick={() => toTwin(twin!.version!)}>{UI.toTwin}</Button>
		</div>
	{:else if twinned}
		<div class="newer"><Button onclick={toTemplate}>{UI.toTemplate}</Button></div>
	{/if}
	</details>
</div>

<style>
	.block {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
		margin-block-end: var(--space-gap-inline);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-inline);
	}
	h3 {
		margin: 0;
		font-size: var(--font-size-md);
	}
	.block {
		scroll-margin-block-start: 5rem;
	}
	/* On a phone a box draws no frame of its own: three boxes deep left a field a few letters wide. */
	@media (max-width: 40rem) {
		.block.box {
			padding: 0;
			border: 0;
			background: none;
		}
		.block.box > .inside {
			padding-inline-start: 0;
			border-inline-start: 0;
		}
	}
	.more > summary {
		min-block-size: var(--size-touch);
		padding-block: 0.6rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
		cursor: pointer;
	}
	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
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
	/* The block the dragged one will land on. */
	.block:global([data-drop]) {
		outline: 2px dashed var(--color-text-brand);
		outline-offset: 2px;
	}
	.choice {
		margin: 0 0 var(--space-gap-inline);
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: 0.35rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.layouts {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}
	.layout {
		position: relative;
		display: inline-flex;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		padding: 0.35rem 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		cursor: pointer;
		flex: 1 1 12rem;
		align-items: flex-start;
	}
	.layout:has(input:checked) {
		border-color: var(--color-surface-inverse);
		box-shadow: inset 0 0 0 1px var(--color-surface-inverse);
		background: var(--color-surface-selected);
	}
	.layout:has(input:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.layout input {
		position: absolute;
		opacity: 0;
		inline-size: 1px;
		block-size: 1px;
	}
	.layout-text {
		display: flex;
		flex-direction: column;
		gap: 0.1rem;
	}
	.layout-name {
		font-weight: 600;
	}
	.layout-hint {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		margin: 0 0 var(--space-gap-inline);
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
	/* Stage 5b: the outline's own parts, drawn only for containers or with the builder on. */
	.pick {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		min-block-size: var(--size-touch);
		padding-inline: 0.5rem;
		font-size: var(--font-size-sm);
		cursor: pointer;
	}
	.pick input {
		inline-size: 1.1rem;
		block-size: 1.1rem;
	}
	.note {
		margin: 0 0 var(--space-gap-inline);
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.newer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		margin-block-end: var(--space-gap-inline);
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	h4 {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.inside {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		padding-inline-start: var(--space-gap-inline);
		border-inline-start: 2px solid var(--color-border-default);
	}
</style>
