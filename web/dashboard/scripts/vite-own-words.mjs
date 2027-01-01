// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
/**
 * A page loads only its own language's words. A message file imports its
 * English and Portuguese twins from `en/` and `pt/`; in the built program the
 * words of one language are one file, asked for once at start-up by
 * `$lib/words` and only by a reader who needs it: a Persian page asks for
 * none, an English page for English, a Portuguese page for its own file, which
 * holds Portuguese and only the English it lacks (`words-rest.mjs`). A switch of language reloads the page.
 * The sources are unchanged, and the unit tests read them as written.
 */
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { englishRest } from './words-rest.mjs';

const TWIN = /^import\s+(?!type\b)([^'";]+?)\s+from\s+'([^']*\/(en|pt)\/[^'/]+)';[ \t]*$/gm;
const ALL = 'virtual:words-';
const REST = '?pt-lacks';

/** `from`, as written in `file`, as a path under `src` without its ending. */
function key(src, file, from) {
	const to = from.startsWith('$lib/') ? join(src, 'lib', from.slice(5)) : resolve(dirname(file), from);
	return relative(src, to).replace(/\.ts$/, '').split('\\').join('/');
}

export function twinImports(src, file, code) {
	const used = new Set();
	const out = code.replace(TWIN, (_, what, from, lang) => {
		used.add(lang);
		const asked = `(__${lang}?.['${key(src, file, from)}'] ?? {})`;
		what = what.trim();
		if (what.startsWith('* as ')) return `const ${what.slice(5)} = ${asked};`;
		if (what.startsWith('{')) {
			const names = what
				.slice(1, -1)
				.split(',')
				.map((n) => n.trim())
				.filter((n) => n && !n.startsWith('type '))
				.map((n) => n.replace(/\s+as\s+/, ': '));
			return `const { ${names.join(', ')} } = ${asked};`;
		}
		return `const { default: ${what} } = ${asked};`;
	});
	if (!used.size) return null;
	const names = [...used].map((l) => `${l.toUpperCase()} as __${l}`).join(', ');
	return `import { ${names} } from '$lib/words';\n${out}`;
}

/** Every twin of a language under `src`. */
export function twins(src, lang) {
	return readdirSync(src, { recursive: true })
		.map((f) => f.split('\\').join('/'))
		.filter((f) => new RegExp(`(^|/)${lang}/[^/]+\\.ts$`).test(f) && !f.endsWith('.test.ts'))
		.sort();
}

const FROM = /^(?:import|export)\s+(?!type\b)(?:[^'";]*?\sfrom\s+)?'([^']+)';/gm;

/**
 * What the twins themselves import, and what that imports. Such a file must not
 * wait for the words, which wait for it: it keeps its own twins as written.
 */
export function neededByWords(src) {
	const seen = new Set();
	const queue = [...twins(src, 'en'), ...twins(src, 'pt')].map((f) => join(src, f));
	while (queue.length) {
		const file = queue.pop();
		for (const [, from] of readFileSync(file, 'utf8').matchAll(FROM)) {
			if (!from.startsWith('.') && !from.startsWith('$lib/')) continue;
			const base = from.startsWith('$lib/') ? join(src, 'lib', from.slice(5)) : resolve(dirname(file), from);
			const found = [base, `${base}.ts`, join(base, 'index.ts')].find((f) => f.endsWith('.ts') && existsSync(f));
			if (found && !seen.has(found)) {
				seen.add(found);
				queue.push(found);
			}
		}
	}
	return seen;
}

export function ownWords() {
	const src = resolve('src');
	const needed = neededByWords(src);
	return {
		name: 'karb-own-words',
		apply: 'build',
		enforce: 'pre',
		resolveId: (id) => (id.startsWith(ALL) ? `\0${id}` : undefined),
		async load(id) {
			if (id.endsWith(REST)) {
				const en = id.slice(0, -REST.length);
				const pt = en.replace(/\/en\/([^/]+)$/, '/pt/$1');
				// With no Portuguese twin it stays whole, and still in the one file.
				const source = readFileSync(en, 'utf8');
				return (await englishRest(source, existsSync(pt) ? readFileSync(pt, 'utf8') : '', en)).code;
			}
			if (!id.startsWith(`\0${ALL}`)) return;
			const lang = id.slice(ALL.length + 1);
			const lines = [];
			const map = (name, files, ending) => {
				files.forEach((f, i) => lines.push(`import * as ${name}${i} from '${join(src, f)}${ending(f)}';`));
				return `{ ${files.map((f, i) => `'${f.slice(0, -3)}': ${name}${i}`).join(', ')} }`;
			};
			if (lang === 'en') return [`const en = ${map('e', twins(src, 'en'), () => '')};`, ...lines, 'export default en;'].join('\n');
			const en = map('e', twins(src, 'en'), () => REST);
			const pt = map('p', twins(src, 'pt'), () => '');
			return [...lines, `export default { en: ${en}, pt: ${pt} };`].join('\n');
		},
		transform(code, id) {
			const file = id.split('?')[0];
			// The twins themselves, and what they need, stay as written.
			if (!file.startsWith(src) || !file.endsWith('.ts') || /\/(en|pt)\/[^/]+$/.test(file) || needed.has(file)) return null;
			const out = twinImports(src, file, code);
			return out === null ? null : { code: out, map: null };
		}
	};
}
