/**
 * The pictures on the «ساخت دمو» cards. `scripts/pack-previews.mjs` makes
 * them from `packs/` and writes the manifest; a pack or a look it has no
 * entry for gets a plain card.
 */
import MANIFEST from '$lib/pack-previews.json';

export type Manifest = Record<string, { hash: string; looks: Record<string, { primary: string; accent: string }> }>;

export interface Preview {
	/** The card's picture, 180 px wide. */
	thumb: string;
	/** The same screen at 360 px, opened on request. */
	large: string;
	colors: string[];
}

export function previewOf(base: string, pack: string, look = '', manifest: Manifest = MANIFEST as Manifest): Preview | undefined {
	const colors = manifest[pack]?.looks[look];
	if (!colors) return undefined;
	const stem = `${base}/pack-previews/${look ? `${pack}--${look}` : pack}`;
	return { thumb: `${stem}-180.webp`, large: `${stem}-360.webp`, colors: [colors.primary, colors.accent] };
}
