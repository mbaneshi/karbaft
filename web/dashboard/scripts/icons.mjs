// @ts-nocheck -- a Node build script; the dashboard tsconfig has no Node types.
// Icon sprite generator (FD-27, #82). Run through `scripts/tokens.mjs`, so
// `pnpm tokens` / `pnpm tokens:check` cover it.
//
// Reads `design/icons/icons.json` (our names → Phosphor icon, weights in use,
// RTL mirroring) and the vendored Phosphor SVGs (`@phosphor-icons/core`, MIT,
// a dev dependency: nothing is fetched at build or run time) and writes:
//   - themes/default/static/icons.svg  (one sprite, served by the binary at
//     /static/icons.svg; MiniJinja's `icon()` and the dashboard's `Icon` use it)
//   - web/dashboard/src/lib/components/icons.ts (names, weights, mirroring)

import { existsSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

const WEIGHTS = ['regular', 'fill', 'duotone'];

/** The package's `assets/` folder (its `exports` hide package.json, so walk up from the main entry). */
function phosphorDir() {
	const require = createRequire(import.meta.url);
	let dir = dirname(require.resolve('@phosphor-icons/core'));
	while (!existsSync(join(dir, 'assets', 'regular'))) {
		const up = dirname(dir);
		if (up === dir) throw new Error('@phosphor-icons/core assets not found; run pnpm install');
		dir = up;
	}
	return join(dir, 'assets');
}

/** The inside of one Phosphor SVG (its paths), checked to be plain shapes. */
export function inner(svg, file) {
	const m = /<svg[^>]*viewBox="0 0 256 256"[^>]*>([\s\S]*)<\/svg>/.exec(svg);
	if (!m) throw new Error(`${file}: not a 256×256 Phosphor SVG`);
	const body = m[1].trim();
	if (/<(script|style|image|foreignObject|use)\b|\son\w+=|href=/i.test(body))
		throw new Error(`${file}: unexpected content in an icon`);
	return body;
}

export function symbolId(name, weight) {
	return weight === 'regular' ? name : `${name}-${weight}`;
}

export function iconOutputs(root, header) {
	const manifest = JSON.parse(readFileSync(join(root, 'design/icons/icons.json'), 'utf8'));
	const assets = phosphorDir();
	// Two files: a page asks for the second only when it draws one of its icons.
	const symbols = [];
	const more = [];
	const entries = [];
	for (const [name, icon] of Object.entries(manifest.icons)) {
		if (!/^[a-z0-9-]+$/.test(name)) throw new Error(`icon name ${name}: use a-z, 0-9 and -`);
		for (const w of icon.weights) {
			if (!WEIGHTS.includes(w)) throw new Error(`${name}: unknown weight ${w}`);
			const file = join(assets, w, w === 'regular' ? `${icon.ph}.svg` : `${icon.ph}-${w}.svg`);
			const body = inner(readFileSync(file, 'utf8'), file);
			const flip = icon.flip ? ' data-flip="1"' : '';
			if (icon.sprite && icon.sprite !== 'more') throw new Error(`${name}: unknown sprite ${icon.sprite}`);
			(icon.sprite ? more : symbols).push(
				`<symbol id="${symbolId(name, w)}" viewBox="0 0 256 256"${flip}><g fill="currentColor">${body}</g></symbol>`
			);
		}
		entries.push(`\t'${name}': { weights: ${JSON.stringify(icon.weights)}, flip: ${!!icon.flip}${icon.sprite ? ', more: true' : ''} }`);
	}
	const sheet = (list) =>
		`<svg xmlns="http://www.w3.org/2000/svg"><!-- ${header} Icons: Phosphor (MIT), see NOTICE. -->\n${list.join('\n')}\n</svg>\n`;
	const ts = `// ${header}
// Source: design/icons/icons.json; the sprites are themes/default/static/icons*.svg.

export type IconWeight = 'regular' | 'fill' | 'duotone';

/** Every icon by our name: the weights the sprite holds, whether it mirrors in RTL, and which file holds it. */
export const ICONS: Record<string, { weights: readonly IconWeight[]; flip: boolean; more?: boolean }> = {
${entries.join(',\n')}
};

/** The sprite's URL (served by the binary for both the site and the dashboard). */
export const SPRITE = '/static/icons.svg';
export const MORE_SPRITE = '/static/icons-more.svg';

/** The sprite symbol id of an icon and weight. */
export const symbolId = (name: string, weight: IconWeight): string =>
	weight === 'regular' ? name : \`\${name}-\${weight}\`;
`;
	return {
		'themes/default/static/icons.svg': sheet(symbols),
		'themes/default/static/icons-more.svg': sheet(more),
		'web/dashboard/src/lib/components/icons.ts': ts
	};
}
