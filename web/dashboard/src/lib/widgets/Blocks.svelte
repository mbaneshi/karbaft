<script lang="ts">
	import { getContext } from 'svelte';
	import Button from '$lib/components/Button.svelte';
	import { faDigits } from '$lib/components/digits';
	import { UI } from '$lib/messages/ui';
	import { getSettings } from '$lib/api/settings';
	import { PAGE_JOURNAL, pageBlocks, withSectionIds, type Doc as PageDoc, type PageJournal } from '$lib/pageOps';
	import { listPieces, listShipped } from '$lib/api/compositions';
	import { allPieceDefs, instanceOf, pieceDefs, twinDefs, type PieceRow, type Shipped } from './pieces';
	import SaveTemplate from './SaveTemplate.svelte';
	import BlockPicker from './BlockPicker.svelte';
	import LessonHint from './LessonHint.svelte';
	import StyleFields from './StyleFields.svelte';
	import Outline from './Outline.svelte';
	import { PIECE_ACTIONS, isContainer, type Block, type OutlineCx, type PieceActions } from './outline';
	import type { Errors, FieldSchema, ObjectSchema } from '$lib/types';
	const BAND_LABELS = { light: UI.bandLight, muted: UI.bandMuted, brand: UI.bandBrand, inverse: UI.bandInverse };
	type Band = keyof typeof BAND_LABELS;
	interface Section {
		id?: string;
		/** One of the four bands, or a step of the site's palette. */
		band?: string;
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

	const isBand = (b: string | undefined) => b !== undefined && b in BAND_LABELS;
	/** Per section, bumped when a swatch replaces a palette step, so that section's fold starts again from it. */
	let swatched = $state<Record<number, number>>({});
	function setBand(i: number, band: string) {
		const s = value.sections[i];
		if (s.band !== undefined && !isBand(s.band)) swatched[i] = (swatched[i] ?? 0) + 1;
		if (band) s.band = band;
		else delete s.band;
	}
	/** A section's style keys are stored flat on it; `space_block` is its `spacing`. */
	const sectionKey = (k: string) => (k === 'space_block' ? 'spacing' : k);
	/** In the fold `surface` is the palette step only: a band is the swatches'. */
	function sectionRead(section: Section, k: string): unknown {
		if (k === 'surface') return isBand(section.band) ? undefined : section.band;
		return (section as unknown as Record<string, unknown>)[sectionKey(k)];
	}
	function sectionWrite(section: Section, k: string, v: unknown) {
		const s = section as unknown as Record<string, unknown>;
		if (k === 'surface') {
			if (v !== undefined) section.band = v as string;
			else if (!isBand(section.band)) delete section.band;
			return;
		}
		if (v === undefined) delete s[sectionKey(k)];
		else s[sectionKey(k)] = v;
	}
	let {
		id,
		label,
		field,
		value = $bindable({ sections: [] }),
		/** Pointers relative to the doc: `/sections/0/blocks/1/props/title`. */
		errorCodes = {}
	}: { id: string; label: string; field: FieldSchema; value: Doc; errorCodes?: Errors } = $props();

	/**
	 * The section's style form. The swatches above set a band; when the
	 * schema lists steps of the site's palette, `surface` stays in the fold
	 * as one select of those steps, else it is left out.
	 */
	const sectionStyle = $derived.by((): ObjectSchema | undefined => {
		const s = field['x-style']?.section;
		if (!s) return undefined;
		const surface = s.properties?.surface;
		const steps = (surface?.enum ?? []).map((v, i) => ({ v, label: surface?.['x-labels']?.[i] })).filter((o) => o.v === null || !isBand(o.v as string));
		if (steps.length > 1) {
			const palette: FieldSchema = { ...surface, enum: steps.map((o) => o.v), 'x-labels': steps.map((o) => o.label ?? String(o.v)), 'x-label': UI.paletteSurface };
			return { ...s, properties: { ...s.properties, surface: palette } };
		}
		const properties = Object.fromEntries(Object.entries(s.properties ?? {}).filter(([k]) => k !== 'surface'));
		return { ...s, properties, 'x-order': (s['x-order'] ?? []).filter((k) => k !== 'surface') };
	});
	/** Every type the page sections may hold (chrome blocks fill the site's slots, never a section). */
	const defs = $derived((field['x-blocks'] ?? []).filter((d) => d.group !== 'chrome'));

	/**
	 * The page builder's switch (the `layout` settings group, UI primitives
	 * stage 5b-2), read once; off on any error. Off, the picker offers no
	 * container and nothing can be selected or wrapped; a stored container
	 * still shows, and can be edited, emptied or removed.
	 */
	let builder = $state(false);
	/**
	 * The site's pieces (stage 5c-2): read with the switch on, or when the
	 * page already holds a piece (a stored instance stays editable); never
	 * otherwise, so with the switch off and no piece the editor is today's.
	 */
	let rows = $state<PieceRow[]>([]);
	const refreshPieces = () =>
		listPieces().then(
			(r) => void (rows = r ?? []),
			() => void (rows = [])
		);
	/** The base catalogue's twins (stage 5d), read when the pieces are. */
	let shipped = $state<Shipped[]>([]);
	const refreshShipped = () =>
		Promise.resolve()
			.then(() => listShipped())
			.then(
				(r) => void (shipped = r ?? []),
				() => void (shipped = [])
			);
	$effect(() => {
		getSettings('layout').then(
			(r) => {
				builder = r.value?.enabled === true;
				const placed = [...pageBlocks(value as unknown as PageDoc).values()].some((b) => b.version !== undefined);
				if (builder || placed) void Promise.all([refreshPieces(), refreshShipped()]);
			},
			() => (builder = false)
		);
	});
	const actions = getContext<PieceActions | undefined>(PIECE_ACTIONS);
	const journal = getContext<PageJournal | undefined>(PAGE_JOURNAL);

	/** The picker's options by purpose group, in catalogue order; ungrouped types last. */
	const grouped = $derived.by(() => {
		const offered = defs.filter((d) => builder || !isContainer(d));
		const groups = (field['x-block-groups'] ?? []).filter((g) => g.id !== 'chrome');
		const out = groups.map((g) => ({ label: g.label, defs: offered.filter((d) => d.group === g.id) })).filter((g) => g.defs.length);
		const rest = offered.filter((d) => !groups.some((g) => g.id === d.group));
		const all = rest.length ? [...out, { label: '', defs: rest }] : out;
		const pieces = builder ? pieceDefs(rows) : [];
		return pieces.length ? [...all, { label: UI.sitePieces, defs: pieces }] : all;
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
		const found = grouped.flatMap((g) => g.defs).find((d) => d.type === type);
		// With the page builder on, a twinned type is placed as its twin (stage 5d).
		const def = (builder && twins.find((t) => t.type === type)) || found;
		if (!found || !def) return;
		value.sections[i].blocks.push(def.version !== undefined ? instanceOf(def, () => newId()) : { id: newId(), type, props: {} });
	}
	/** Said to screen readers after a block moves. */
	let announce = $state('');

	const twins = $derived(twinDefs(shipped, defs));
	const cx: OutlineCx = $derived({
		id,
		field,
		defs,
		grouped,
		errorCodes,
		builder,
		journal,
		pieces: [...allPieceDefs(rows), ...twins],
		twins,
		refreshPieces,
		actions,
		announce: (text: string) => (announce = text),
		newId
	});
</script>

<div class="blocks" role="group" aria-labelledby="{id}-l">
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
					{#key swatched[i] ?? 0}
						<StyleFields
							idPrefix="{id}-{i}-style-"
							label={UI.sectionStyle}
							schema={sectionStyle}
							read={(k) => sectionRead(section, k)}
							write={(k, v) => sectionWrite(section, k, v)}
						/>
					{/key}
				{/key}
			{/if}
			<Outline {cx} bind:list={section.blocks} prefix="{id}-{i}" ptr="/sections/{i}/blocks" />
			<BlockPicker groups={grouped} where={name} onpick={(t) => addBlock(i, t)} />
			<p class="learn"><LessonHint id="blocks" /> {UI.aboutBlocks}</p>
		</div>
	{/each}
	<div><Button icon="plus" onclick={addSection}>{UI.addSection}</Button></div>
	{#if builder}<div><SaveTemplate doc={() => withSectionIds(value as unknown as PageDoc)} onsaved={refreshPieces} /></div>{/if}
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
	.section {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		padding: var(--space-inset-card);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-sunken);
		gap: var(--space-gap-inline);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-inline);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.heading {
		display: flex;
		align-items: center;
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
	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}
	.chip {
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
	.chip:has(input:checked) {
		border-color: var(--color-surface-inverse);
		box-shadow: inset 0 0 0 1px var(--color-surface-inverse);
		background: var(--color-surface-selected);
	}
	.chip:has(input:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.chip input {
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
	.learn {
		display: flex;
		align-items: center;
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
