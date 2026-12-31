// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
/**
 * A Portuguese reader needs English only where Portuguese lacks a text. From an
 * English twin this takes out every text its Portuguese twin has under the same
 * export and key, so `merge` ends at the same words with less to fetch. A text
 * here is a string, a list or a function: an object is looked into instead, and
 * anything whose kind cannot be read from the source is kept.
 */
import { parseAst, transformWithOxc } from 'vite';

const TEXT = new Set(['Literal', 'TemplateLiteral', 'ArrayExpression', 'ArrowFunctionExpression', 'FunctionExpression']);

const keyOf = (p) => (p.type === 'Property' && !p.computed ? (p.key.name ?? String(p.key.value)) : null);

/** `export const NAME = { … }`, by name. */
function objects(ast) {
	const found = new Map();
	for (const node of ast.body)
		if (node.type === 'ExportNamedDeclaration' && node.declaration?.type === 'VariableDeclaration')
			for (const d of node.declaration.declarations) if (d.init?.type === 'ObjectExpression') found.set(d.id.name, d.init);
	return found;
}

function overridden(en, pt, at, out) {
	const there = new Map(pt.properties.map((p) => [keyOf(p), p.value]));
	for (const p of en.properties) {
		const key = keyOf(p);
		const other = key === null ? undefined : there.get(key);
		if (!other) continue;
		if (p.value.type === 'ObjectExpression') {
			if (other.type === 'ObjectExpression') overridden(p.value, other, [...at, key], out);
		} else if (TEXT.has(other.type)) out.push({ path: [...at, key], start: p.start, end: p.end });
	}
}

/** The English twin's program without what Portuguese overrides, and what was taken out. */
export async function englishRest(enSource, ptSource, name = 'twin.ts') {
	const js = async (source) => (await transformWithOxc(source, name.replace(/\?.*$/, ''))).code;
	const [en, pt] = await Promise.all([js(enSource), js(ptSource)]);
	const theirs = objects(parseAst(pt));
	const out = [];
	for (const [exported, object] of objects(parseAst(en))) if (theirs.has(exported)) overridden(object, theirs.get(exported), [exported], out);
	let code = en;
	for (const { start, end } of [...out].sort((a, b) => b.start - a.start)) {
		const comma = /^\s*,/.exec(code.slice(end));
		code = code.slice(0, start) + code.slice(end + (comma ? comma[0].length : 0));
	}
	return { code, removed: out.map((r) => r.path) };
}
