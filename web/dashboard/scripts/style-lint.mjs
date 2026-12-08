#!/usr/bin/env node
// @ts-nocheck -- a Node build script; the dashboard tsconfig has no Node types.
// No hard-coded colour, size or radius in the dashboard (FD-27, #82).
//
// Scans the styles under web/dashboard/src: `.css` files, `<style>` blocks
// and `style="…"` attributes of `.svelte` files. Fails on:
//   - a colour literal: #hex, rgb()/rgba()/hsl()/hsla()/hwb()/lab()/lch()/
//     oklab()/oklch()/color(), or a named colour (white, black, red, …);
//   - a border radius that is not a token (`var(--radius-…)`, or a calc() on
//     one), 0 or 50 %;
//   - a font size that is not a token (`var(--font-size-…)`), `inherit` or `1em`;
//   - the touch-target size written out (44px / 2.75rem; use `--size-touch`);
//   - any `--kit-` stand-in (absorbed into design/tokens/).
// Generated token files (`src/lib/tokens/`) are skipped. Offline,
// dependency-free; `pnpm lint:styles` (CI) exits 1 with file:line per finding.

import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SRC = join(ROOT, 'src');
const SKIP = [join(SRC, 'lib/tokens')];

const NAMED = [
	'white', 'black', 'red', 'green', 'blue', 'gray', 'grey', 'yellow', 'orange', 'purple',
	'pink', 'brown', 'navy', 'teal', 'silver', 'maroon', 'olive', 'lime', 'aqua', 'fuchsia'
];
const COLOR_FN = /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i;
const HEX = /(^|[^&\w-])#[0-9a-f]{3,8}\b/i;
const NAMED_RE = new RegExp(`(^|[\\s,:(])(${NAMED.join('|')})(?=[\\s,;)!]|$)`, 'i');
const COLOR_PROPS = /^(color|background(-color)?|border(-[a-z-]+)?|outline(-color)?|fill|stroke|box-shadow|text-shadow|caret-color|accent-color|text-decoration(-color)?|column-rule(-color)?|--[a-z0-9-]+)$/;

/** Findings for one block of CSS declarations starting at `line0`. */
export function lintCss(css, line0 = 1) {
	const out = [];
	// Drop comments, keep line numbers.
	const text = css.replace(/\/\*[\s\S]*?\*\//g, (m) => m.replace(/[^\n]/g, ' '));
	const re = /([a-z-]+)\s*:\s*([^;{}]+)/gi;
	let m;
	while ((m = re.exec(text))) {
		const [, propRaw, valueRaw] = m;
		const prop = propRaw.toLowerCase();
		const value = valueRaw.trim();
		const line = line0 + text.slice(0, m.index).split('\n').length - 1;
		const at = (why) => out.push({ line, why: `${prop}: ${value} — ${why}` });
		if (/--kit-/.test(value) || prop.startsWith('--kit-')) at('a --kit- stand-in; use the design token');
		if (COLOR_FN.test(value) || HEX.test(value)) at('a colour literal; use a color.* token');
		else if (COLOR_PROPS.test(prop) && NAMED_RE.test(value)) at('a named colour; use a color.* token');
		if (/^border(-[a-z]+)*-radius$/.test(prop) && !/^(0|50%|inherit|var\(--radius-[a-z0-9-]+\)|calc\(var\(--radius-[a-z0-9-]+\)[^#]*\))$/.test(value))
			at('a literal radius; use a radius.* token');
		if (prop === 'font-size' && !/^(inherit|1em|var\(--font-size-[a-z0-9-]+\))$/.test(value))
			at('a literal font size; use a font.size.* token');
		if (/(^|[^\d.])(44px|2\.75rem)\b/.test(value)) at('the touch size written out; use var(--size-touch)');
	}
	return out;
}

/** The CSS parts of a `.svelte` file with their first line. */
export function svelteStyles(src) {
	const parts = [];
	const lineOf = (i) => src.slice(0, i).split('\n').length;
	for (const m of src.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g))
		parts.push({ css: m[1], line: lineOf(m.index + m[0].indexOf('>') + 1) });
	for (const m of src.matchAll(/\sstyle="([^"]*)"/g)) parts.push({ css: m[1], line: lineOf(m.index) });
	return parts;
}

function* files(dir) {
	for (const name of readdirSync(dir)) {
		const p = join(dir, name);
		if (SKIP.some((s) => p.startsWith(s))) continue;
		if (statSync(p).isDirectory()) yield* files(p);
		else if (/\.(css|svelte)$/.test(name)) yield p;
	}
}

export function lintAll() {
	const findings = [];
	for (const file of files(SRC)) {
		const src = readFileSync(file, 'utf8');
		const parts = file.endsWith('.css') ? [{ css: src, line: 1 }] : svelteStyles(src);
		for (const { css, line } of parts)
			for (const f of lintCss(css, line)) findings.push(`${relative(ROOT, file)}:${f.line}: ${f.why}`);
	}
	return findings;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	const findings = lintAll();
	if (findings.length > 0) {
		console.error(`hard-coded colour, size or radius (FD-27); use the design tokens:\n  ${findings.join('\n  ')}`);
		process.exit(1);
	}
	console.log('styles use tokens only');
}
