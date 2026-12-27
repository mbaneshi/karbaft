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

/** Rewrites the twin imports of one compiled module; `keyOf(source)` says which sources are twins. */
export function rewriteTwinImports(code, ast, keyOf) {
	const edits = [];
	for (const n of ast.body) {
		if (n.type !== 'ImportDeclaration') continue;
		const t = keyOf(n.source.value);
		if (!t) continue;
		const text = readFromRegistry(n.specifiers, t.lang, t.key);
		edits.push([n.start, n.end, text ?? '']);
	}
	if (!edits.length) return null;
	let out = code;
	for (const [s, e, t] of edits.sort((a, b) => b[0] - a[0])) out = out.slice(0, s) + t + out.slice(e);
	return `import { __twin } from '${VIRT}';\n${out}`;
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
		load(id) {
			if (id === `\0${VIRT}`) {
				// In dev and in tests the twins stay ordinary imports: nothing to load.
				if (!build) return 'export const __twin = () => ({}); export const twinChain = () => []; export async function loadTwins() {}';
				const l = langs();
				return `
const loaded = {};
const LOADERS = { ${l.map((x) => `${x}: () => import('${VIRT}/${x}')`).join(', ')} };
const EMPTY = {};
/** A twin file of a loaded language; nothing of one that is not loaded. */
export function __twin(lang, key) {
	const l = loaded[lang];
	if (!l) return EMPTY;
	if (!(key in l)) throw new Error('missing twin ' + lang + ' ' + key);
	return l[key];
}
/** The languages whose words a reader of \`locale\` needs: Persian is in the code; the others fall back to English. */
export const twinChain = (locale) => (locale === 'fa' || !(locale in LOADERS) ? [] : locale === 'en' ? ['en'] : ['en', locale]);
export async function loadTwins(chain) {
	await Promise.all(chain.filter((x) => !loaded[x]).map(async (x) => { loaded[x] = (await LOADERS[x]()).default; }));
}`;
			}
			if (id.startsWith(`\0${VIRT}/`)) {
				const lang = id.slice(`\0${VIRT}/`.length);
				const files = twinFiles(srcDir)[lang] ?? [];
				const lines = files.map((f, i) => `import * as m${i} from ${JSON.stringify(f)};`);
				const entries = files.map((f, i) => `${JSON.stringify(twinOf(f, srcDir).key)}: m${i}`);
				return `${lines.join('\n')}\nexport default { ${entries.join(', ')} };`;
			}
			return null;
		},
		async transform(code, id) {
			if (!build || this.environment?.config?.consumer !== 'client') return null;
			if (!id.startsWith(srcDir) || /\.test\./.test(id) || id.includes('?')) return null;
			if (twinOf(id, srcDir) || !/\.(ts|js|svelte)$/.test(id.split('?')[0])) return null;
			if (!/['"][^'"]*\/(?:en|pt|[a-z]{2})\/[^'"]*['"]/.test(code)) return null;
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
			if (!found.size) return null;
			const out = rewriteTwinImports(code, ast, (s) => found.get(s) ?? null);
			return out ? { code: out, map: null } : null;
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
