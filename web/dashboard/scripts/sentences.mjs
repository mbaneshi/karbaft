// Turns the simple functions of the message files into texts with named places, and lists what it does not dare.
// Run in web/dashboard: node scripts/sentences.mjs [--write] [--late FILE] [--only a,b]. Goes away with the last function.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import ts from 'typescript';

const WRITE = process.argv.includes('--write');
const arg = (n) => (process.argv.includes(n) ? process.argv[process.argv.indexOf(n) + 1] : null);
const late = new Set(arg('--late') ? readFileSync(arg('--late'), 'utf8').split('\n').filter(Boolean) : []);
const only = arg('--only')?.split(',');
const all = execFileSync('git', ['ls-files', '-co', '--exclude-standard', 'src', 'e2e'], { encoding: 'utf8' }).split('\n').filter((f) => /\.(ts|svelte)$/.test(f) && existsSync(f));
const text = new Map(all.map((f) => [f, readFileSync(f, 'utf8')]));

const target = (from, spec) => {
	const p = spec.startsWith('$lib') ? 'src/lib' + spec.slice(4) : spec.startsWith('.') ? relative('.', resolve(dirname(from), spec)) : null;
	return p && [p, `${p}.ts`, `${p}/index.ts`].find((x) => text.has(x));
};
const bare = (n) => (n && (ts.isAsExpression(n) || ts.isSatisfiesExpression(n) || ts.isParenthesizedExpression(n)) ? bare(n.expression) : n);
const parse = (f) => ts.createSourceFile(f, text.get(f), ts.ScriptTarget.Latest, true);
const consts = (sf) => new Map(sf.statements.filter(ts.isVariableStatement).flatMap((s) => s.declarationList.declarations.map((d) => [d.name.getText(), bare(d.initializer)])));
const imports = (sf) => new Map(sf.statements.filter((s) => ts.isImportDeclaration(s) && s.importClause?.namedBindings?.elements).flatMap((s) => s.importClause.namedBindings.elements.map((e) => [e.name.text, { file: target(sf.fileName, s.moduleSpecifier.text), name: (e.propertyName ?? e.name).text }])));
const prop = (o, k) => o && ts.isObjectLiteralExpression(o) && bare(o.properties.find((p) => ts.isPropertyAssignment(p) && (p.name.text ?? p.name.getText()) === k)?.initializer);
function* functions(o, path = []) {
	for (const p of o.properties) {
		if (!ts.isPropertyAssignment(p)) continue;
		const v = bare(p.initializer), at = [...path, p.name.text ?? p.name.getText()];
		if (ts.isObjectLiteralExpression(v)) yield* functions(v, at);
		else if (ts.isArrowFunction(v) || ts.isFunctionExpression(v)) yield [at, v];
	}
}

/** A template of its own parameters, as a text; or why it is none. `names`: what the Persian calls them. */
function plain(fn, names) {
	if (!ts.isArrowFunction(fn)) return 'not an arrow';
	const own = fn.parameters.map((p) => p.name.getText());
	if (fn.parameters.some((p) => p.questionToken || p.initializer || p.dotDotDotToken || !ts.isIdentifier(p.name))) return 'an argument that may be left out';
	const b = bare(fn.body);
	if (ts.isBlock(b)) return 'has a body of its own';
	if (ts.isStringLiteralLike(b)) return own.length ? 'an argument it does not use' : 'takes nothing: called by a name found at run time';
	if (!ts.isTemplateExpression(b)) return /[=!]==? ?[01]\b|> ?1\b/.test(b.getText()) ? 'counts: forms by hand' : 'chooses between texts';
	let out = b.head.text;
	const how = {};
	for (const s of b.templateSpans) {
		const e = s.expression, code = e.getText();
		const id = ts.isIdentifier(e) ? code : /^(\w+)\.toLocaleString\(('[\w-]+'|NUM|NUMBER_TAG)\)$/.exec(code)?.[1];
		if (!id || !own.includes(id)) return /[=!]==? ?[01]\b|> ?1\b/.test(code) ? 'counts: forms by hand' : code.includes('?') ? 'chooses between texts' : `calls something: ${code.slice(0, 40)}`;
		const name = names[own.indexOf(id)];
		how[name] = ts.isIdentifier(e) ? how[name] ?? 'as it is' : 'in digits';
		out += `{${name}}` + s.literal.text;
	}
	if (/[\n\r]/.test(out)) return 'more than one line';
	if ((out.match(/[{}]/g) ?? []).length !== 2 * b.templateSpans.length) return 'has braces of its own';
	return { out, how };
}

const quote = (s) => { const q = s.includes("'") && !s.includes('"') ? '"' : "'"; return q + s.replaceAll('\\', '\\\\').replaceAll(q, '\\' + q) + q; };
// Comments blanked, every offset kept.
const blank = (s) => s.replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->|(?<=^|\s)\/\/[^\n]*/g, (c) => c.replace(/[^\n]/g, ' '));
const code = new Map(all.map((f) => [f, blank(text.get(f))]));
const esc = (s) => s.replace(/[$.]/g, '\\$&');
function aliases(f, home, name) {
	const s = code.get(f), out = new Set();
	for (const m of s.matchAll(/import\s*\{([^}]*)\}\s*from\s*'([^']+)'|\{([^}]*)\}\s*=\s*await import\('([^']+)'\)/g))
		if (target(f, m[2] ?? m[4]) === home) for (const b of (m[1] ?? m[3]).split(',')) { const [a, c] = b.trim().split(/\s+as\s+|\s*:\s*/); if (a === name) out.add(c ?? a); }
	// `const T = SETTINGS.preview;`: the part under a name of its own. An alias is [its name, the keys it stands for].
	const parts = [...out].map((a) => [a, []]);
	for (const [a] of [...parts]) for (const m of s.matchAll(new RegExp(`const (\\w+) = ${esc(a)}((?:\\.\\w+)+);`, 'g'))) parts.push([m[1], m[2].slice(1).split('.')]);
	return parts;
}
/** The end of a call's brackets and its arguments, read by the TypeScript parser. */
function call(s, open) {
	const sf = ts.createSourceFile('x.ts', 'f' + s.slice(open), ts.ScriptTarget.Latest, true);
	let n = sf.statements[0]; while (n && !(ts.isCallExpression(n) && n.expression.getText() === 'f')) n = ts.forEachChild(n, (c) => (c.pos === n.pos ? c : undefined));
	return n && { end: open + n.end - 1, args: n.arguments.map((a) => a.getText()) };
}

const edits = new Map(), report = [];
const edit = (f, node, s) => edits.set(f, [...(edits.get(f) ?? []), [node.getStart(), node.end, s]]);
const turned = [];
for (const home of all) {
	if (!home.startsWith('src/') || /\.test\.ts$|\/(en|pt)\//.test(home) || !home.endsWith('.ts') || !/bilingual/.test(text.get(home)) || home === 'src/lib/i18n.ts') continue;
	const sf = parse(home), imp = imports(sf), row = { home, turned: 0, left: [], used: new Set([home]) };
	const twin = (n) => { const i = n && ts.isIdentifier(n) && imp.get(n.text); return i?.file ? { file: i.file, node: consts(parse(i.file)).get(i.name) } : null; };
	for (const [name, init] of consts(sf)) {
		if (!init || !ts.isCallExpression(init) || init.expression.getText() !== 'bilingual') continue;
		const fa = bare(init.arguments[0]), twins = init.arguments.slice(1).map(twin);
		if (!fa || !ts.isObjectLiteralExpression(fa)) continue;
		for (const t of twins) if (t) row.used.add(t.file);
		// `export const MODULES = { ...OWN_MODULES, … }`: the same texts under the name the pages know.
		const same = [name, ...[...consts(sf)].filter(([n, v]) => n !== name && v && new RegExp(`\\.\\.\\.${esc(name)}\\b|[(=,]\\s*${esc(name)}\\s*[,)]`).test(v.getText())).map(([n]) => n)];
		const users = all.map((f) => [f, same.flatMap((n) => aliases(f, home, n))]).concat([[home, same.map((n) => [n, []])]]).filter(([, a]) => a.length);
		const fns = [...functions(fa)];
		if (fns.length) for (const [f] of users) row.used.add(f);
		for (const [path, fn] of fns) {
			const no = (why) => row.left.push([`${name}.${path.join('.')}`, why]);
			const names = fn.parameters.map((p) => p.name.getText());
			const types = fn.parameters.map((p) => p.type?.getText());
			const own = plain(fn, names);
			if (typeof own === 'string') { no(own); continue; }
			if (types.some((t) => t !== 'string' && t !== 'number')) { no(`an argument of type ${types.find((t) => t !== 'string' && t !== 'number')}`); continue; }
			const number = names.find((n, i) => types[i] === 'number' && own.how[n] !== 'in digits');
			if (number) { no(`a number written as it is ({${number}}): an id, a year or a count?`); continue; }
			const others = twins.map((t) => ({ t, node: path.reduce((o, k) => prop(o, k), t?.node) }));
			if (others.some((o) => !o.node)) { no('a language lacks it'); continue; }
			const says = others.map((o) => (ts.isArrowFunction(o.node) ? plain(o.node, names) : 'is no function in a language'));
			const bad = says.find((s) => typeof s === 'string');
			if (bad) { no(`${bad} (another language)`); continue; }
			const places = (s) => [...new Set(s.out.match(/\{\w+\}/g))].sort().join();
			if (says.some((s) => places(s) !== places(own)) || Object.keys(own.how).length !== names.length) { no('not the same places in every language'); continue; }
			let why = null;
			for (const [f, as] of users) for (const [a, part] of as) if (part.every((k, i) => path[i] === k)) for (const m of code.get(f).matchAll(new RegExp(`(?<![\\w$.'/-])${esc(a)}(?![\\w$'/-])`, 'g'))) {
				let i = m.index + a.length, k = part.length;
				if (part.length && code.get(f).slice(0, m.index).endsWith('const ')) continue;
				if (!part.length && as.some(([, p]) => p.length && new RegExp(`^${esc(p.map((x) => '.' + x).join(''))};`).test(code.get(f).slice(i)))) continue;
				if (/(import|export)\s*(const\s*)?\{?[^;{}]*$/.test(code.get(f).slice(Math.max(0, m.index - 200), m.index)) || /\{[^{}=;]*$/.test(code.get(f).slice(Math.max(0, m.index - 300), m.index)) && /^[^{}=;]*\}\s*(from|= await import)/.test(code.get(f).slice(i))) continue;
				if (f === home && !part.length && /(const |\.\.\.)$/.test(code.get(f).slice(0, m.index))) continue;
				for (; k < path.length; k++) { const next = /^\s*\??\.\s*([\w$]+)/.exec(code.get(f).slice(i)); if (!next || next[1] !== path[k]) { if (next) k = -1; break; } i += next[0].length; }
				if (k === -1) continue;
				const line = code.get(f).slice(0, m.index).split('\n').length;
				// The whole file handed on is a bag of words for a screen document, which names texts only.
				if (k === 0) continue;
				if (k < path.length) why = `reached another way: ${f}:${line}`;
				else if (code.get(f)[i] !== '(') why = `handed on, not called: ${f}:${line}`;
				else if (f.startsWith('e2e/')) why = `used in a browser test: ${f}:${line}`;
				else if (call(code.get(f), i)?.args.length !== names.length) why = `called with other arguments: ${f}:${line}`;
				if (why) break;
			}
			if (why) { no(why); continue; }
			row.turned++;
			turned.push({ home, users, path, names });
			edit(home, fn, quote(own.out));
			others.forEach((o, i) => edit(o.t.file, o.node, quote(says[i].out)));
			turned.at(-1).edits = [[home, fn], ...others.map((o) => [o.t.file, o.node])];
		}
	}
	if (row.turned || row.left.length) { row.late = [...row.used].filter((f) => late.has(f)); row.skip = row.late.length > 0 || !!(only && !only.some((o) => home.includes(o))); report.push(row); }
}

const go = new Set(report.filter((r) => !r.skip).map((r) => r.home));
if (WRITE) {
	const out = new Map(text);
	const keep = new Map();
	for (const t of turned) if (go.has(t.home)) for (const [f, n] of t.edits) keep.set(f, (keep.get(f) ?? new Set()).add(n.getStart()));
	for (const [f, es] of edits) { let s = out.get(f); for (const [a, b, r] of es.filter(([a]) => keep.get(f)?.has(a)).sort((x, y) => y[0] - x[0])) s = s.slice(0, a) + r + s.slice(b); out.set(f, s); }
	for (const t of turned) if (go.has(t.home)) for (const [f, as] of t.users) for (const [a, part] of as) {
		if (!part.every((k, i) => t.path[i] === k)) continue;
		const re = new RegExp(`(?<![\\w$.'/-])${esc([a, ...t.path.slice(part.length)].join('.'))}\\(`);
		for (let m; (m = re.exec(blank(out.get(f)))); ) {
			const s = out.get(f), open = m.index + m[0].length - 1, c = call(s, open);
			const places = t.names.map((n, i) => (c.args[i] === n ? n : `${n}: ${c.args[i]}`)).join(', ');
			out.set(f, `${s.slice(0, m.index)}phrase(${s.slice(m.index, open)}, { ${places} })${s.slice(c.end)}`);
		}
		const s = out.get(f);
		if (/\bphrase\(/.test(s) && !/import \{ phrase \}|\{ phrase \} = await/.test(s)) {
			const at = [...s.matchAll(/^([ \t]*)import [^;]*;[^\n]*\n/gm)].at(-1);
			out.set(f, at ? s.slice(0, at.index + at[0].length) + `${at[1]}import { phrase } from '$lib/phrase';\n` + s.slice(at.index + at[0].length) : `import { phrase } from '$lib/phrase';\n${s}`);
		}
	}
	for (const [f, s] of out) if (s !== text.get(f)) writeFileSync(f, s);
}
writeFileSync(arg('--report') ?? '/dev/stdout', JSON.stringify(report.map(({ used, ...r }) => ({ ...r, used: used.size })), null, 1));
