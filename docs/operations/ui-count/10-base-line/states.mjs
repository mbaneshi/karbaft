// Counts, by reading the source and not by running it, the places where a
// screen writes its own waiting, empty or error state instead of the kit's
// Skeleton, EmptyState or ErrorPanel. From the repository root:
//   node docs/operations/ui-count/10-base-line/states.mjs > docs/operations/ui-count/10-base-line/states.json
// Rules (a place is the outermost element that fits; it is counted once):
//   waiting  an element with aria-busy, or one that prints a text named
//            loading/uploading/waiting, with no Skeleton in it or in the
//            branch around it. A button's own busy mark is not counted.
//   empty    the branch shown when a list has no items, or a block element
//            whose only content is a text named none*/no*/empty*, with no
//            EmptyState in it.
//   error    an element with role="alert", or with a class that says error or
//            failure, that is not an ErrorPanel. A message under a form counts.
// Every place was read once by hand on 2026-12-28; NOT_A_STATE lists what fits
// a rule and is something else. Read the new places again before comparing.
// The kit itself (src/lib/components) is the shared one and is left out;
// dev-kit screens only show it, so their samples are not states.
import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve } from 'node:path';

const DASH = resolve('web/dashboard');
const { parse } = createRequire(join(DASH, 'package.json'))('svelte/compiler');
const SRC = join(DASH, 'src');
const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(join(d, e.name)) : [join(d, e.name)]));
const rel = (f) => relative(SRC, f);
const files = walk(SRC).filter((f) => f.endsWith('.svelte') && !/\.story\.svelte$|\/testing\//.test(f));

const nodes = (f) => f?.nodes ?? [];
const kids = (n) => [...nodes(n.fragment), ...nodes(n.consequent), ...nodes(n.alternate), ...nodes(n.body), ...nodes(n.fallback), ...nodes(n.pending), ...nodes(n.then), ...nodes(n.catch)];
const some = (n, p) => p(n) || kids(n).some((k) => some(k, p));
const uses = (list, name) => list.some((n) => some(n, (x) => x.type === 'Component' && x.name === name));
const isEl = (n) => n.type === 'RegularElement';
const attr = (n, name) => (n.attributes ?? []).find((a) => a.type === 'Attribute' && a.name === name);
const text = (a) => (Array.isArray(a?.value) ? a.value.map((v) => v.data ?? '').join('') : '');
const src = (code, n) => code.slice(n.start, n.end);
const shown = (n) => some(n, (x) => isEl(x) || x.type === 'ExpressionTag' || (x.type === 'Text' && x.data.trim()));
const blank = (n) => n.type === 'Comment' || (n.type === 'Text' && !n.data.trim());

const NONE = /\.length\s*===?\s*0\b|!\s*[\w.?()[\]]+\.length\b/;
const SOME = /^[\w.?()[\]\s]+\.length(\s*>\s*0)?$/;
const WAIT = /\b(loading|uploading|waiting)\w*$/i;
const NO_TEXT = /\.(none|no[A-Z]\w*|empty\w*|\w+(None|Empty))$/;

// [kind, file, words on the place's own two lines]
const NOT_A_STATE = [
	['waiting', 'routes/outbox/+page.svelte', 'OUTBOX.waiting'], // a number of messages
	['waiting', 'routes/fleet/requests/DomainDialog.svelte', 'COPY.waitingRecords'], // the state of a domain
	['empty', 'routes/fleet/requests/DomainDialog.svelte', 'COPY.noAddress'], // a reason, no list
	['empty', 'routes/account/+page.svelte', 'ACCOUNT.phoneNone'], // one value
	['empty', 'routes/colleagues/+page.svelte', 'T.alertsNone'], // one value
	['empty', 'routes/fleet/+page.svelte', 'FLEET.noReportYet'], // one value
	['empty', 'routes/charges/+page.svelte', 'CHARGES.noPhone'], // one value
	['empty', 'routes/appointments/settings/+page.svelte', 'APPT.noSms'], // a warning
	['error', 'routes/appointments/settings/+page.svelte', 'APPT.noSms'], // a warning
	['error', 'routes/daftar/query/+page.svelte', 'DAFTAR.query.truncated'], // a warning
	['empty', 'routes/content/week/+page.svelte', 'WEEK.noTakeBack'], // a rule of the channel
	['empty', 'routes/outbox/+page.svelte', 'OUTBOX.noResend'], // a rule
	['empty', 'routes/crm/queue/+page.svelte', 'CRM.noApprovePermission'], // a missing right
	['empty', 'routes/modules/Unlock.svelte', 'MODULES.noTopupRight'], // a missing right
	['empty', 'routes/setup/+page.svelte', 'SETUP.noToken'], // an error, counted there
	['empty', 'routes/fleet/requests/+page.svelte', "st === 'provisioning'"], // a list of steps
	['empty', 'routes/mcp/+page.svelte', 'k.types?.length'] // one value
];

function places(code, file) {
	const out = [];
	const lines = code.split('\n');
	const add = (kind, n) => {
		const line = code.slice(0, n.start).split('\n').length;
		const here = lines.slice(line - 1, line + 1).join('\n');
		if (!NOT_A_STATE.some(([k, f, words]) => k === kind && f === file && here.includes(words))) out.push({ kind, line });
	};
	const expr = (n) => (n.type === 'ExpressionTag' ? src(code, n.expression).replace(/\(.*\)$/s, '') : '');
	function visit(n, branch, done) {
		done = { ...done };
		if (isEl(n) && n.name !== 'button') {
			const waits = attr(n, 'aria-busy') || nodes(n.fragment).some((k) => WAIT.test(expr(k)));
			if (waits && !done.waiting) {
				if (!uses([n], 'Skeleton') && !uses(branch, 'Skeleton')) add('waiting', n);
				done.waiting = true;
			}
			const own = nodes(n.fragment).filter((k) => !blank(k));
			if (!done.empty && !['span', 'td', 'dd', 'option', 'bdi', 'a'].includes(n.name) && own.length === 1 && NO_TEXT.test(expr(own[0]))) {
				add('empty', n);
				done.empty = true;
			}
			const alert = text(attr(n, 'role')) === 'alert' || /(^|[\s-])(error|failure)(\s|$)/.test(text(attr(n, 'class')));
			if (alert && !done.error) {
				add('error', n);
				done.error = true;
			}
		}
		const none = (list, at) => {
			const real = list.filter((k) => !blank(k));
			if (done.empty || !real.length || !real.some(shown)) return done;
			if (!uses(real, 'EmptyState')) add('empty', at);
			return { ...done, empty: true };
		};
		if (n.type === 'IfBlock') {
			const test = src(code, n.test);
			const yes = NONE.test(test) && !/&&\s*!\w*(busy|loading)/i.test(test) ? none(nodes(n.consequent), n.test) : done;
			for (const k of nodes(n.consequent)) visit(k, nodes(n.consequent), yes);
			const no = SOME.test(test) ? none(nodes(n.alternate), n.alternate?.nodes[0] ?? n) : done;
			for (const k of nodes(n.alternate)) visit(k, nodes(n.alternate), no);
			return;
		}
		if (n.type === 'EachBlock' && n.fallback) {
			const no = none(nodes(n.fallback), n.fallback.nodes[0]);
			for (const k of nodes(n.fallback)) visit(k, nodes(n.fallback), no);
			for (const k of nodes(n.body)) visit(k, nodes(n.body), done);
			return;
		}
		for (const k of kids(n)) visit(k, n.type.endsWith('Block') ? kids(n) : branch, done);
	}
	const root = parse(code, { modern: true }).fragment;
	for (const n of root.nodes) visit(n, [], {});
	return { out, shared: Object.fromEntries(['Skeleton', 'EmptyState', 'ErrorPanel'].map((c) => [c, uses(root.nodes, c)])) };
}

const found = {};
for (const f of files) {
	const r = rel(f);
	if (r.startsWith('lib/components/') || r.startsWith('routes/dev-kit/')) continue;
	found[r] = places(readFileSync(f, 'utf8'), r);
}

// Which files a route draws with: its page and all it imports, followed through.
const at = (from, spec) => {
	const base = spec.startsWith('$lib') ? join(SRC, 'lib', spec.slice(4)) : spec.startsWith('.') ? resolve(dirname(from), spec) : null;
	return base && [base, `${base}.ts`, `${base}.js`, join(base, 'index.ts')].find((p) => existsSync(p) && statSync(p).isFile());
};
function reach(page) {
	const seen = new Set();
	const todo = [page];
	while (todo.length) {
		const f = todo.pop();
		if (!f || seen.has(f)) continue;
		seen.add(f);
		if (/\.(svelte|ts|js)$/.test(f)) for (const m of readFileSync(f, 'utf8').matchAll(/(?:from|import)\s*\(?\s*['"]([^'"]+)['"]/g)) todo.push(at(f, m[1]));
	}
	return [...seen].map(rel);
}
const tally = (list) => {
	const t = { waiting: 0, empty: 0, error: 0 };
	for (const f of list) for (const p of found[f]?.out ?? []) t[p.kind]++;
	return t;
};
const routes = {};
for (const f of walk(join(SRC, 'routes')).filter((f) => f.endsWith('+page.svelte')).sort()) {
	const r = '/' + relative(join(SRC, 'routes'), dirname(f));
	const all = reach(f);
	routes[r] = { own: tally(all.filter((x) => x.startsWith('routes/'))), lib: tally(all.filter((x) => x.startsWith('lib/'))) };
}
const sum = (pick) => {
	const list = Object.keys(found).filter(pick);
	const with_ = (k) => list.filter((f) => found[f].out.some((p) => p.kind === k)).length;
	return { files: list.length, places: tally(list), filesWith: { waiting: with_('waiting'), empty: with_('empty'), error: with_('error') } };
};
console.log(
	JSON.stringify(
		{
			totals: { all: sum(() => true), pages: sum((f) => f.endsWith('+page.svelte')), parts: sum((f) => f.startsWith('routes/') && !f.endsWith('+page.svelte')), lib: sum((f) => f.startsWith('lib/')) },
			sharedUse: Object.fromEntries(['Skeleton', 'EmptyState', 'ErrorPanel'].map((c) => [c, Object.values(found).filter((x) => x.shared[c]).length])),
			routes,
			places: Object.fromEntries(['waiting', 'empty', 'error'].map((k) => [k, Object.entries(found).flatMap(([f, x]) => x.out.filter((p) => p.kind === k).map((p) => `${f}:${p.line}`))]))
		},
		null,
		'\t'
	)
);
