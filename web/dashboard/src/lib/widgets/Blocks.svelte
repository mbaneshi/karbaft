<script lang="ts">
	import { fieldMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import { under } from '$lib/pointers';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { BlockDef, Errors, FieldSchema } from '$lib/types';

	interface Block {
		id: string;
		type: string;
		/** Absent: the type's default layout. */
		variant?: string;
		props: Record<string, unknown>;
	}
	const BAND_LABELS = { light: UI.bandLight, muted: UI.bandMuted, brand: UI.bandBrand, inverse: UI.bandInverse };
	type Band = keyof typeof BAND_LABELS;
	interface Doc {
		sections: { band?: Band; spacing?: string; blocks: Block[] }[];
	}
	const BANDS = Object.keys(BAND_LABELS) as Band[];

	function setBand(i: number, band: string) {
		if (band) value.sections[i].band = band as Band;
		else delete value.sections[i].band;
	}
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

	const defs = $derived(field['x-blocks'] ?? []);
	let chosen = $state<Record<number, string>>({});

	function newId() {
		const bytes = crypto.getRandomValues(new Uint8Array(8));
		const chars = 'abcdefghijklmnopqrstuvwxyz0123456789';
		return `b-${Array.from(bytes, (b) => chars[b % chars.length]).join('')}`;
	}

	function addSection() {
		value.sections.push({ blocks: [] });
	}
	function removeSection(i: number) {
		value.sections.splice(i, 1);
	}
	function addBlock(i: number) {
		const type = chosen[i] ?? defs[0]?.type;
		if (!type) return;
		value.sections[i].blocks.push({ id: newId(), type, props: {} });
	}
	function removeBlock(i: number, j: number) {
		value.sections[i].blocks.splice(j, 1);
	}
	function move(i: number, j: number, by: -1 | 1) {
		const blocks = value.sections[i].blocks;
		const k = j + by;
		if (k < 0 || k >= blocks.length) return;
		[blocks[j], blocks[k]] = [blocks[k], blocks[j]];
	}
	const blockError = (i: number, j: number, key: 'type' | 'id' | 'variant') => {
		const c = errorCodes[`/sections/${i}/blocks/${j}/${key}`];
		return c ? fieldMessage(c) : undefined;
	};
</script>

<div class="blocks" role="group" aria-labelledby="{id}-l">
	<span id="{id}-l">{label}</span>
	{#each value.sections as section, i (i)}
		<div class="section" role="group" aria-label="{UI.section} {i + 1}">
			<h3>{UI.section} {i + 1}</h3>
			<label for="{id}-band{i}">{UI.sectionBand}</label>
			<select id="{id}-band{i}" value={section.band ?? ''} onchange={(e) => setBand(i, e.currentTarget.value)}>
				<option value="">{UI.bandNone}</option>
				{#each BANDS as b (b)}<option value={b}>{BAND_LABELS[b]}</option>{/each}
			</select>
			{#each section.blocks as block, j (block.id)}
				{@const def = defs.find((d) => d.type === block.type)}
				<div class="block" role="group" aria-label={def?.label ?? block.type}>
					<h4>{def?.label ?? block.type}</h4>
					{#each [blockError(i, j, 'type'), blockError(i, j, 'id'), blockError(i, j, 'variant')] as msg}
						{#if msg}<p class="error" role="alert">{msg}</p>{/if}
					{/each}
					{#if def && (def.variants?.length ?? 0) > 1}
						<label for="{id}-{i}-{j}-variant">{UI.blockVariant}</label>
						<select
							id="{id}-{i}-{j}-variant"
							value={block.variant ?? def.variants?.[0]?.id}
							onchange={(e) => setVariant(block, def, e.currentTarget.value)}
						>
							{#each def.variants ?? [] as v (v.id)}<option value={v.id}>{v.label}</option>{/each}
						</select>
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
					<button type="button" onclick={() => move(i, j, -1)} disabled={j === 0}>{UI.moveUp}</button>
					<button
						type="button"
						onclick={() => move(i, j, 1)}
						disabled={j === section.blocks.length - 1}>{UI.moveDown}</button
					>
					<button type="button" onclick={() => removeBlock(i, j)}>{UI.removeBlock}</button>
				</div>
			{/each}
			<label for="{id}-t{i}">{UI.blockType}</label>
			<select
				id="{id}-t{i}"
				value={chosen[i] ?? defs[0]?.type}
				onchange={(e) => (chosen[i] = e.currentTarget.value)}
			>
				{#each defs as d (d.type)}<option value={d.type}>{d.label}</option>{/each}
			</select>
			<button type="button" onclick={() => addBlock(i)}>{UI.addBlock}</button>
			<button type="button" onclick={() => removeSection(i)}>{UI.removeSection}</button>
		</div>
	{/each}
	<button type="button" onclick={addSection}>{UI.addSection}</button>
</div>
