import type { BlockDef } from '$lib/types';

type Node = { type?: string; children?: Node[] };

/**
 * What a refused draft's pointer names: the section's number, the block's
 * label and the field's label, as the editor shows them. Null when the
 * pointer is not into a block's fields.
 */
export function badPart(pointer: string | undefined, doc: unknown, blocks: BlockDef[]) {
	const m = /^\/doc\/sections\/(\d+)\/blocks\/(\d+)((?:\/children\/\d+)*)\/props\/([^/]+)/.exec(pointer ?? '');
	if (!m) return null;
	const [, s, b, inner, key] = m;
	let node = (doc as { sections?: { blocks?: Node[] }[] })?.sections?.[+s]?.blocks?.[+b] as Node | undefined;
	for (const i of inner.match(/\d+/g) ?? []) node = node?.children?.[+i];
	const def = blocks.find((d) => d.type === node?.type);
	const prop = def?.schema.properties?.[key] as { 'x-label'?: string } | undefined;
	return { section: +s + 1, block: def?.label ?? node?.type ?? '', field: prop?.['x-label'] ?? key };
}
