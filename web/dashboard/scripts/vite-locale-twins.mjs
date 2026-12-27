// @ts-nocheck -- a Node build helper; the dashboard tsconfig has no Node types.
// A language's words are loaded only when it is read (ADR 0028 follow-up).
//
// Source stays as it is: a message file imports its twins (`./en/guides`) and
// passes them to bilingual(fa, en, pt), which stays synchronous. In the BUILD
// (client only) this plugin
//   1. rewrites every static import of a twin file (any file in a directory named
//      by a two-letter language under src/: `en/`, `pt/`) into a read from a
//      registry: `const { GUIDES: EN_GUIDES } = __twin('en', 'lib/messages/en/guides.ts')`;
//   2. builds one chunk per language (`virtual:karb-twins/en`) that holds every
//      file of that language and fills the registry;
//   3. fails the build when a twin file is still reachable from the first page
//      without that chunk (twinLeaks), so the split cannot creep back.
// `src/hooks.client.ts` loads the chunks of the owner's language before the app's
// first screen, so no screen changes and bilingual() needs no promise.
// A language whose chunk is not loaded reads as `{}`: bilingual() then keeps the
// text of the language it falls back to (resolve() merges en over fa, pt over en).
import fs from 'node:fs';
import path from 'node:path';

const VIRT = 'virtual:karb-twins';
const LANG_DIR = /^[a-z]{2}$/;

/** `{ lang, key }` for a file inside a twin directory of src, else null. */
export function twinOf(file, srcDir) {
	const rel = path.relative(srcDir, file.split('?')[0]);
	if (rel.startsWith('..')) return null;
	const parts = rel.split(path.sep);
	const dir = parts.length > 1 ? parts[parts.length - 2] : '';
	return LANG_DIR.test(dir) ? { lang: dir, key: parts.join('/') } : null;
}

/** Every twin file of src, as absolute paths grouped by language. */
export function twinFiles(srcDir) {
	const out = {};
	const walk = (d) => {
		for (const e of fs.readdirSync(d, { withFileTypes: true })) {
			const p = path.join(d, e.name);
			if (e.isDirectory()) walk(p);
			else if (/\.(ts|json)$/.test(e.name) && !/\.test\./.test(e.name)) {
				const t = twinOf(p, srcDir);
				if (t) (out[t.lang] ??= []).push(p);
			}
		}
	};
	walk(srcDir);
	return out;
}

/** The coverage files that say which of a language's message files lack some words (kept true by a test). */
const BASELINES = { pt: 'src/lib/messages/portuguese-baseline.json', en: 'src/lib/messages/english-baseline.json' };

/** The names (`lib/messages/charges`) of the files whose twin in `lang` is not complete. */
export function incompleteNames(root, lang) {
	const f = BASELINES[lang];
	if (!f) return null; // no coverage known: every file counts as incomplete
	const counts = JSON.parse(fs.readFileSync(path.join(root, f), 'utf8'));
	return new Set(Object.entries(counts).filter(([, n]) => n > 0).map(([k]) => k.replace(/\.ts$/, '')));
}

/** The source files (`lib/messages/sales.ts`) whose English is incomplete: their Persian words go with the English chunk. null: unknown, so all of them. */
export function englishGaps(root) {
	const names = incompleteNames(root, 'en');
	return names && new Set([...names].map((n) => `${n}.ts`));
}

/**
 * Which English files go into the chunk of `lang`: those the language has no twin of, or has an
 * incomplete one. Where it is complete, English is never read, so it is not shipped.
 */
export function englishNeeded(enKey, lang, files, incomplete) {
	const own = enKey.replace(`/en/`, `/${lang}/`);
	if (!files.has(own)) return true;
	if (!incomplete) return true;
	return incomplete.has(enKey.replace('/en/', '/').replace(/\.[a-z]+$/, ''));
}

/** The statement that replaces one import declaration, or null for a side-effect import. */
export function readFromRegistry(spec, lang, key) {
	const call = `__twin(${JSON.stringify(lang)}, ${JSON.stringify(key)})`;
	if (!spec.length) return null;
	const named = [];
	let whole = null;
	let dflt = null;
	for (const s of spec) {
		if (s.type === 'ImportNamespaceSpecifier') whole = s.local.name;
		else if (s.type === 'ImportDefaultSpecifier') dflt = s.local.name;
		else named.push(`${s.imported.name ?? s.imported.value}: ${s.local.name}`);
	}
	const out = [];
	if (whole) out.push(`const ${whole} = ${call};`);
	if (dflt) out.push(`const ${dflt} = ${call}.default;`);
	if (named.length) out.push(`const { ${named.join(', ')} } = ${call};`);
	return out.join(' ');
}

/** The edits that turn the twin imports of one compiled module into registry reads. */
export function importEdits(ast, keyOf) {
	const edits = [];
	for (const n of ast.body) {
		if (n.type !== 'ImportDeclaration') continue;
		const t = keyOf(n.source.value);
		if (!t) continue;
		edits.push([n.start, n.end, readFromRegistry(n.specifiers, t.lang, t.key) ?? '']);
	}
	return edits;
}

export function applyEdits(code, edits) {
	let out = code;
	for (const [s, e, t] of [...edits].sort((a, b) => b[0] - a[0])) out = out.slice(0, s) + t + out.slice(e);
	return out;
}

/** Rewrites the twin imports of one compiled module; `keyOf(source)` says which sources are twins. */
export function rewriteTwinImports(code, ast, keyOf) {
	const edits = importEdits(ast, keyOf);
	return edits.length ? `import { __twin } from '${VIRT}';\n${applyEdits(code, edits)}` : null;
}

const GLOBALS = new Set(['undefined', 'Math', 'Intl', 'Number', 'String', 'Array', 'Object', 'JSON', 'Date', 'NaN', 'Infinity']);

/**
 * True when an expression reads nothing of its module: every name it uses is declared inside
 * it (a parameter, a local) or is a plain global. Such a Persian argument of bilingual() can
 * move to the Persian chunk; one that uses a helper or a constant of its module stays in the code.
 */
export function isSelfContained(node) {
	const declared = new Set();
	const refs = new Set();
	let impure = false;
	const walk = (n, parent, key) => {
		if (!n || typeof n.type !== 'string') return;
		if (n.type === 'ThisExpression' || n.type === 'Super') impure = true;
		if (n.type === 'Identifier') {
			const prop = parent?.type === 'MemberExpression' && key === 'property' && !parent.computed;
			const okey = parent?.type === 'Property' && key === 'key' && !parent.computed;
			if (!prop && !okey) refs.add(n.name);
		}
		if (n.type === 'VariableDeclarator' && n.id.type === 'Identifier') declared.add(n.id.name);
		if (/Function/.test(n.type)) {
			for (const p of n.params) {
				if (p.type === 'Identifier') declared.add(p.name);
				else impure = true; // a destructured parameter: leave it where it is
			}
			if (n.id?.name) declared.add(n.id.name);
		}
		for (const k in n) {
			const v = n[k];
			if (Array.isArray(v)) v.forEach((x) => walk(x, n, k));
			else if (v && typeof v === 'object') walk(v, n, k);
		}
	};
	walk(node, null, null);
	return !impure && [...refs].every((r) => declared.has(r) || GLOBALS.has(r));
}

/** The bilingual() calls of a compiled module whose Persian argument can leave the code. */
export function persianCalls(ast) {
	const out = [];
	const walk = (n) => {
		if (!n || typeof n.type !== 'string') return;
		if (n.type === 'CallExpression' && n.callee.type === 'Identifier' && n.callee.name === 'bilingual' && n.arguments.length >= 2) {
			const a = n.arguments[0];
			if (isSelfContained(a)) out.push(a);
			return; // a call inside a Persian argument stays with it
		}
		for (const k in n) {
			const v = n[k];
			if (Array.isArray(v)) v.forEach(walk);
			else if (v && typeof v === 'object') walk(v);
		}
	};
	walk(ast);
	return out;
}

/**
 * The twin files that sit in a chunk reachable by static imports from the entry chunks
 * (the first page), as `[chunk, module]` pairs. Dynamic imports are not followed: a
 * language chunk is reached only that way.
 */
export function twinLeaks(bundle, srcDir) {
	const chunks = Object.values(bundle).filter((c) => c.type === 'chunk');
	const byName = new Map(chunks.map((c) => [c.fileName, c]));
	const seen = new Set();
	const walk = (c) => {
		if (!c || seen.has(c.fileName)) return;
		seen.add(c.fileName);
		for (const i of c.imports ?? []) walk(byName.get(i));
	};
	chunks.filter((c) => c.isEntry).forEach(walk);
	const leaks = [];
	for (const name of seen)
		for (const m of Object.keys(byName.get(name).modules ?? {}))
			if (!m.startsWith('\0') && twinOf(m, srcDir)) leaks.push([name, m]);
	return leaks;
}

export function localeTwins(root) {
	const srcDir = path.resolve(root, 'src');
	const langs = () => Object.keys(twinFiles(srcDir)).sort();
	let build = false;
	/** Persian words taken out of each source file: file -> [[key, code]]. */
	const persian = new Map();
	const candidates = () => {
		const out = [];
		const walk = (d) => {
			for (const e of fs.readdirSync(d, { withFileTypes: true })) {
				const p = path.join(d, e.name);
				if (e.isDirectory()) walk(p);
				else if (/\.(ts|js)$/.test(e.name) && !/\.test\./.test(e.name) && !twinOf(p, srcDir) && fs.readFileSync(p, 'utf8').includes('bilingual(')) out.push(p);
			}
		};
		walk(srcDir);
		return out;
	};
	return {
		name: 'karb-locale-twins',
		enforce: 'post',
		configResolved(c) {
			build = c.command === 'build';
		},
		resolveId(id) {
			if (id === VIRT || id.startsWith(`${VIRT}/`)) return `\0${id}`;
			return null;
		},
		async load(id) {
			if (id === `\0${VIRT}`) {
				// In dev and in tests the twins stay ordinary imports: nothing to load.
				if (!build) return 'export const __twin = () => ({}); export const __fa = (k, v) => v; export const twinChain = () => []; export async function loadTwins() {}';
				const l = langs();
				return `
import { LOCALE } from '$lib/i18n';
import { createRegistry } from '$lib/twinRegistry';
const reg = createRegistry(LOCALE, { ${['fa', ...l].map((x) => `${x}: () => import('${VIRT}/${x}')`).join(', ')} });
export const __twin = reg.twin;
export const __fa = reg.fa;
export const twinChain = () => reg.chainOf(LOCALE);
export const loadTwins = reg.load;`;
			}
			if (id === `\0${VIRT}/fa`) {
				// Every source file is compiled first, so the table is complete.
				for (const f of candidates()) await this.load({ id: f });
				const rows = [...persian.values()].flat().map(([k, code]) => `${JSON.stringify(k)}: (${code})`);
				return `export default { ${rows.join(',\n')} };`;
			}
			if (id.startsWith(`\0${VIRT}/`)) {
				const lang = id.slice(`\0${VIRT}/`.length);
				const all = twinFiles(srcDir);
				let files = all[lang] ?? [];
				if (lang !== 'en') {
					const own = new Set(files.map((f) => twinOf(f, srcDir).key));
					const incomplete = incompleteNames(root, lang);
					files = [...files, ...(all.en ?? []).filter((f) => englishNeeded(twinOf(f, srcDir).key, lang, own, incomplete))];
				}
				const lines = files.map((f, i) => `import * as m${i} from ${JSON.stringify(f)};`);
				const entries = files.map((f, i) => `${JSON.stringify(twinOf(f, srcDir).key)}: m${i}`);
				// A text English lacks falls back to Persian, which only a reader of Persian gets: so the
				// Persian words of the files whose English is incomplete travel with this chunk too.
				const gaps = englishGaps(root);
				let fa = [];
				if (!gaps || gaps.size) {
					for (const f of candidates()) await this.load({ id: f });
					fa = [...persian.entries()]
						.filter(([f]) => !gaps || gaps.has(path.relative(srcDir, f).split(path.sep).join('/')))
						.flatMap(([, rows]) => rows)
						.map(([k, code]) => `${JSON.stringify(k)}: (${code})`);
				}
				return `${lines.join('\n')}\nexport default { ${[...entries, ...fa].join(',\n')} };`;
			}
			return null;
		},
		async transform(code, id) {
			if (!build || this.environment?.config?.consumer !== 'client') return null;
			if (!id.startsWith(srcDir) || /\.test\./.test(id) || id.includes('?')) return null;
			if (twinOf(id, srcDir) || !/\.(ts|js|svelte)$/.test(id.split('?')[0])) return null;
			const mayImport = /['"][^'"]*\/(?:en|pt|[a-z]{2})\/[^'"]*['"]/.test(code);
			if (!mayImport && !code.includes('bilingual(')) return null;
			let ast;
			try {
				ast = this.parse(code);
			} catch {
				return null;
			}
			const found = new Map();
			for (const n of ast.body) {
				if (n.type !== 'ImportDeclaration') continue;
				const r = await this.resolve(n.source.value, id);
				const t = r && !r.external ? twinOf(r.id, srcDir) : null;
				if (t) found.set(n.source.value, t);
			}
			const edits = importEdits(ast, (s) => found.get(s) ?? null);
			// The Persian argument of bilingual() goes to the Persian chunk when it reads nothing of its module.
			const rel = path.relative(srcDir, id).split(path.sep).join('/');
			const rows = [];
			persianCalls(ast).forEach((a, i) => {
				const key = `${rel}#${i}`;
				rows.push([key, code.slice(a.start, a.end)]);
				edits.push([a.start, a.end, `__fa(${JSON.stringify(key)})`]);
			});
			persian.set(id, rows);
			if (!edits.length) return null;
			return { code: `import { __twin, __fa } from '${VIRT}';\n${applyEdits(code, edits)}`, map: null };
		},
		generateBundle(_, bundle) {
			if (this.environment?.config?.consumer !== 'client') return;
			const leaks = twinLeaks(bundle, srcDir);
			if (leaks.length)
				this.error(
					`a language file is back in the first page: ${leaks
						.slice(0, 5)
						.map(([c, m]) => `${path.relative(srcDir, m)} in ${c}`)
						.join('; ')}. Import twins only from a message file (they are loaded per language, see scripts/vite-locale-twins.mjs).`
				);
		}
	};
}
