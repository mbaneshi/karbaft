<script lang="ts">
	import { dropIndex, reorder } from './reorder';
	import { movedTo } from '$lib/messages/pagePreview';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { fieldMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import { under } from '$lib/pointers';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import BlockPicker from './BlockPicker.svelte';
	import LessonHint from './LessonHint.svelte';
	import StyleFields from './StyleFields.svelte';
	import BindFields from './BindFields.svelte';
	import ActionFields from './ActionFields.svelte';
	import type { BlockDef, Errors, FieldSchema, ObjectSchema } from '$lib/types';

	interface Block {
		id: string;
		type: string;
		/** Absent: the type's default layout. */
		variant?: string;
		props: Record<string, unknown>;
		/** Steps of the site's scales: `space_after`, `hide_below`, `hide_from`. */
		style?: Record<string, unknown>;
		/** What a block that reads shows (stage 4a); absent: its props decide. */
		bind?: Record<string, unknown>;
		/** What a block that acts runs (stage 4b); absent: its props decide. */
		on?: Record<string, unknown>;
	}
	const BAND_LABELS = { light: UI.bandLight, muted: UI.bandMuted, brand: UI.bandBrand, inverse: UI.bandInverse };
	type Band = keyof typeof BAND_LABELS;
	interface Section {
		id?: string;
		band?: Band;
		spacing?: string;
		gap?: string;
		width?: string;
		hide_below?: string;
		hide_from?: string;
		blocks: Block[];
	}
	interface Doc {
		sections: Section[];
	}
	/** Section backgrounds, «همرنگ صفحه» (none) first; each shown with a colour chip. */
	const BANDS: ('' | Band)[] = ['', ...(Object.keys(BAND_LABELS) as Band[])];
	const bandLabel = (b: '' | Band) => (b ? BAND_LABELS[b] : UI.bandNone);

	function setBand(i: number, band: string) {
		if (band) value.sections[i].band = band as Band;
		else delete value.sections[i].band;
	}
	/** A section's style keys are stored flat on it; `space_block` is its `spacing`. */
	const sectionKey = (k: string) => (k === 'space_block' ? 'spacing' : k);
	function sectionWrite(section: Section, k: string, v: unknown) {
		const s = section as unknown as Record<string, unknown>;
		if (v === undefined) delete s[sectionKey(k)];
		else s[sectionKey(k)] = v;
	}
	function blockWrite(block: Block, k: string, v: unknown) {
		const style = { ...(block.style ?? {}) };
		if (v === undefined) delete style[k];
		else style[k] = v;
		if (Object.keys(style).length) block.style = style;
		else delete block.style;
	}
	function bindWrite(block: Block, bind: Record<string, unknown> | undefined) {
		if (bind) block.bind = bind;
		else delete block.bind;
	}
	function onWrite(block: Block, on: Record<string, unknown> | undefined) {
		if (on) block.on = on;
		else delete block.on;
	}
	/** The public source a block that reads names, as the schema lists it. */
	const sourceOf = (def: BlockDef | undefined) => (field['x-sources'] ?? []).find((s) => s.name === def?.reads?.source);
	function setVariant(block: Block, def: BlockDef, v: string) {
		// The default layout is stored as no variant (v1 shape).
		if (v === def.variants?.[0]?.id) delete block.variant;
		else block.variant = v;
	}

	let {
		id,
		label,
		field,
		value = $bindable({ sections: [] }),
		/** Pointers relative to the doc: `/sections/0/blocks/1/props/title`. */
		errorCodes = {}
	}: { id: string; label: string; field: FieldSchema; value: Doc; errorCodes?: Errors } = $props();

	/** The section's style form: the swatches above already set its surface. */
	const sectionStyle = $derived.by((): ObjectSchema | undefined => {
		const s = field['x-style']?.section;
		if (!s) return undefined;
		const properties = Object.fromEntries(Object.entries(s.properties ?? {}).filter(([k]) => k !== 'surface'));
		return { ...s, properties, 'x-order': (s['x-order'] ?? []).filter((k) => k !== 'surface') };
	});
	const blockStyle = $derived(field['x-style']?.block);
	/** Every type the page sections may hold (chrome blocks fill the site's slots, never a section). */
	const defs = $derived((field['x-blocks'] ?? []).filter((d) => d.group !== 'chrome'));
	/** The picker's options by purpose group, in catalogue order; ungrouped types last. */
	const grouped = $derived.by(() => {
		const groups = (field['x-block-groups'] ?? []).filter((g) => g.id !== 'chrome');
		const out = groups.map((g) => ({ label: g.label, defs: defs.filter((d) => d.group === g.id) })).filter((g) => g.defs.length);
		const rest = defs.filter((d) => !groups.some((g) => g.id === d.group));
		return rest.length ? [...out, { label: '', defs: rest }] : out;
	});
	function newId(prefix = 'b') {
		const bytes = crypto.getRandomValues(new Uint8Array(8));
		const chars = 'abcdefghijklmnopqrstuvwxyz0123456789';
		return `${prefix}-${Array.from(bytes, (b) => chars[b % chars.length]).join('')}`;
	}

	function addSection() {
		value.sections.push({ id: newId('s'), blocks: [] });
	}
	function removeSection(i: number) {
		value.sections.splice(i, 1);
	}
	function addBlock(i: number, type: string) {
		if (!defs.some((d) => d.type === type)) return;
		value.sections[i].blocks.push({ id: newId(), type, props: {} });
	}
	function removeBlock(i: number, j: number) {
		value.sections[i].blocks.splice(j, 1);
	}
	/** Said to screen readers after a block moves. */
	let announce = $state('');
	function put(i: number, from: number, to: number) {
		const blocks = value.sections[i].blocks;
		if (to < 0 || to >= blocks.length || from === to) return;
		const name = defs.find((d) => d.type === blocks[from].type)?.label ?? blocks[from].type;
		value.sections[i].blocks = reorder(blocks, from, to);
		announce = movedTo(name, faDigits(to + 1));
	}
	function move(i: number, j: number, by: -1 | 1) {
		put(i, j, j + by);
	}

	/** Dragging by the handle: the pointer's height over the section's blocks decides the place. */
	let root: HTMLElement | undefined = $state();
	function drag(e: PointerEvent, i: number, j: number) {
		if (e.button > 0) return;
		const handle = e.currentTarget as HTMLElement;
		const section = handle.closest('.section');
		const els = () => [...(section?.querySelectorAll<HTMLElement>('.block') ?? [])];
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
			if (ev.type === 'pointerup') put(i, j, target);
		};
		window.addEventListener('pointermove', over);
		window.addEventListener('pointerup', end);
		window.addEventListener('pointercancel', end);
	}
	const blockError = (i: number, j: number, key: 'type' | 'id' | 'variant') => {
		const c = errorCodes[`/sections/${i}/blocks/${j}/${key}`];
		return c ? fieldMessage(c) : undefined;
	};
</script>

<div class="blocks" role="group" aria-labelledby="{id}-l" bind:this={root}>
	<span id="{id}-l" class="title">{label}</span>
	<p class="kit-visually-hidden" role="status" aria-live="polite">{announce}</p>
	{#each value.sections as section, i (i)}
		{@const name = `${UI.section} ${faDigits(i + 1)}`}
		<div class="section" role="group" aria-label={name}>
			<div class="head">
				<div class="heading">
					<h2>{name}</h2>
					<LessonHint id="ladder" />
				</div>
				<Button variant="quiet" icon="trash" onclick={() => removeSection(i)}>{UI.removeSection}</Button>
			</div>
			<fieldset class="choice">
				<legend>{UI.sectionBand}</legend>
				<div class="chips">
					{#each BANDS as b (b)}
						<label class="chip">
							<input
								type="radio"
								name="{id}-band{i}"
								value={b}
								checked={(section.band ?? '') === b}
								onchange={() => setBand(i, b)}
							/>
							<span class="swatch band-{b || 'none'}" aria-hidden="true"></span>
							<span>{bandLabel(b)}</span>
						</label>
					{/each}
				</div>
				<LessonHint id="bands" />
			</fieldset>
			{#if sectionStyle}
				{#key section}
					<StyleFields
						idPrefix="{id}-{i}-style-"
						label={UI.sectionStyle}
						schema={sectionStyle}
						read={(k) => (section as unknown as Record<string, unknown>)[sectionKey(k)]}
						write={(k, v) => sectionWrite(section, k, v)}
					/>
				{/key}
			{/if}
			{#each section.blocks as block, j (block.id)}
				{@const def = defs.find((d) => d.type === block.type)}
				<div class="block" role="group" aria-label={def?.label ?? block.type}>
					<div class="head">
						<h3>{def?.label ?? block.type}</h3>
						<div class="tools">
							<button type="button" class="grip" aria-label={UI.drag} title={UI.drag} onpointerdown={(e) => drag(e, i, j)}>⠿</button>
							<Button variant="quiet" icon="arrow-up" aria-label={UI.moveUp} title={UI.moveUp} onclick={() => move(i, j, -1)} disabled={j === 0} />
							<Button
								variant="quiet"
								icon="arrow-down"
								aria-label={UI.moveDown}
								title={UI.moveDown}
								onclick={() => move(i, j, 1)}
								disabled={j === section.blocks.length - 1}
							/>
							<Button variant="quiet" icon="trash" onclick={() => removeBlock(i, j)}>{UI.removeBlock}</Button>
						</div>
					</div>
					{#each [blockError(i, j, 'type'), blockError(i, j, 'id'), blockError(i, j, 'variant')] as msg}
						{#if msg}<p class="error" role="alert">{msg}</p>{/if}
					{/each}
					{#if def && (def.variants?.length ?? 0) > 1}
						<fieldset class="choice">
							<legend>{UI.blockVariant}</legend>
							<div class="layouts">
								{#each def.variants ?? [] as v (v.id)}
									<label class="layout">
										<input
											type="radio"
											name="{id}-{i}-{j}-variant"
											value={v.id}
											checked={(block.variant ?? def.variants?.[0]?.id) === v.id}
											onchange={() => setVariant(block, def, v.id)}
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
					{#if def}
						<SchemaForm
							bare
							idPrefix="{id}-{i}-{j}-"
							schema={def.schema}
							bind:value={block.props}
							errorCodes={under(errorCodes, `/sections/${i}/blocks/${j}/props`)}
						/>
					{/if}
					{#if blockStyle}
						<StyleFields
							idPrefix="{id}-{i}-{j}-style-"
							label={UI.blockStyle}
							schema={blockStyle}
							read={(k) => block.style?.[k]}
							write={(k, v) => blockWrite(block, k, v)}
						/>
					{/if}
					{#if sourceOf(def)}
						<BindFields
							idPrefix="{id}-{i}-{j}-bind-"
							source={sourceOf(def)!}
							read={() => block.bind}
							write={(b) => bindWrite(block, b)}
						/>
					{/if}
					{#if def?.acts}
						<ActionFields
							idPrefix="{id}-{i}-{j}-on-"
							actions={field['x-actions'] ?? []}
							target={String(block.props[def.acts.target_prop] ?? '')}
							read={() => block.on}
							write={(o) => onWrite(block, o)}
						/>
					{/if}
				</div>
			{/each}
			<BlockPicker groups={grouped} where={name} onpick={(t) => addBlock(i, t)} />
			<p class="learn"><LessonHint id="blocks" /> {UI.aboutBlocks}</p>
		</div>
	{/each}
	<div><Button icon="plus" onclick={addSection}>{UI.addSection}</Button></div>
</div>

<style>
	.blocks {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.title {
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.section,
	.block {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.section {
		background: var(--color-surface-sunken);
		gap: var(--space-gap-inline);
	}
	.block {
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
	h2,
	h3 {
		margin: 0;
	}
	h2 {
		font-size: var(--font-size-lg);
	}
	h3 {
		font-size: var(--font-size-md);
	}
	.heading {
		display: flex;
		align-items: center;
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
	.chips,
	.layouts {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}
	.chip,
	.layout {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		padding: 0.35rem 0.75rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		cursor: pointer;
	}
	.layout {
		flex: 1 1 12rem;
		align-items: flex-start;
	}
	.chip:has(input:checked),
	.layout:has(input:checked) {
		border-color: var(--color-surface-inverse);
		box-shadow: inset 0 0 0 1px var(--color-surface-inverse);
		background: var(--color-surface-selected);
	}
	.chip:has(input:focus-visible),
	.layout:has(input:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.chip input,
	.layout input {
		position: absolute;
		opacity: 0;
		inline-size: 1px;
		block-size: 1px;
	}
	.swatch {
		inline-size: 1.25rem;
		block-size: 1.25rem;
		border-radius: var(--radius-pill);
		border: 1px solid var(--color-border-strong);
	}
	/* approximate chips: the public theme draws the real colours */
	.band-none {
		background: var(--color-surface-page);
		border-style: dashed;
	}
	.band-light {
		background: var(--color-surface-raised);
	}
	.band-muted {
		background: var(--color-surface-sunken);
	}
	.band-brand {
		background: var(--color-surface-inverse);
	}
	.band-inverse {
		background: var(--color-text-default);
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
	.learn {
		display: flex;
		align-items: center;
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		margin: 0 0 var(--space-gap-inline);
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
