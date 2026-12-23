// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Starts one `karb serve` for a conformance brand: a fresh data dir, the
// professional pack with the brand's theme, an admin user, then serve.
// Usage: KARB_BIN=<path to karb> node e2e-site/serve.mjs <brand-id> [member|sample]
// With `member`, a second site of the same brand with visitor sign-in on
// (`[end_users]` and an SMS provider that is never called), on its own port and data dir (member.spec.ts): the brand's
// first site, and every baseline made from it, stays as it is.
// With `sample`, a second site with the sample marker in its data folder, as
// `pack apply --demo` leaves it (sample.spec.ts).
// The data dir is `$TMPDIR/karb-site-e2e/<brand>` (the publish test opens
// its SQLite file to queue a changeset).

import { spawn, spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const id = process.argv[2];
const bin = process.env.KARB_BIN;
if (!bin) throw new Error('set KARB_BIN to the karb binary');

const BRANDS = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'brands.json'), 'utf8'));
if (!(id in BRANDS) || id.startsWith('$')) throw new Error(`unknown brand ${id}`);
const member = process.argv[3] === 'member';
const sample = process.argv[3] === 'sample';
if (process.argv[3] && !member && !sample) throw new Error('usage: serve.mjs <brand-id> [member|sample]');
const { theme, palette } = BRANDS[id];
const port = BRANDS[id].port + (member ? 20 : sample ? 40 : 0);

const dataDir = (brand) => join(tmpdir(), 'karb-site-e2e', brand);
const dir = dataDir(process.argv[3] ? `${id}-${process.argv[3]}` : id);
rmSync(dir, { recursive: true, force: true });
mkdirSync(join(dir, 'data'), { recursive: true });
const config = join(dir, 'site.toml');
// A sign-in page asks for a number only where an SMS provider is set. This one
// is never called (no test posts a number); its key is made here.
let sms = '';
if (member) {
	const key = join(dir, 'sms.key');
	writeFileSync(key, randomUUID(), { mode: 0o600 });
	sms = `\n[[sms]]\nprovider = "smsgate"\nkey_file = "${key}"\napi_base = "http://127.0.0.1:9"\nuser = "test"\n`;
}
writeFileSync(
	config,
	`data_dir = "${join(dir, 'data')}"\nbind = "127.0.0.1:${port}"\nbase_url = "http://127.0.0.1:${port}/"\n${member ? '\n[end_users]\n' : ''}${sms}`
);
// The professional pack as it was before the packs moved to version 2 (UI
// primitives stage 5d-2): the brand baselines (two-brands.spec.ts,
// type-pairs.spec.ts) compare brands, not a pack's design, so a pack redesign
// must not move them. packs-v2.spec.ts shows the version 2 homes.
const pack = JSON.parse(
	readFileSync(
		join(ROOT, 'crates/server/tests/fixtures/packs-before-stage5/professional/pack.json'),
		'utf8'
	)
);
// A brand's palette (steps.spec.ts) stands beside its theme, so the theme stays
// the one its pack ships.
pack.theme = palette ? { ...theme, palette } : theme;
// Every module stays on: the block catalogue (catalogue.spec.ts) renders the
// booking block too, which needs appointments (the pack would switch it off, #366).
delete pack.modules;
// The menu the automatic one would show, set explicitly: the catalogue page
// (catalogue.spec.ts) is published at test time and must not change the
// home page's menu.
pack.chrome = {
	menu: [
		...pack.pages.filter((p) => p.published && p.slug !== 'home' && p.slug !== 'privacy').map((p) => ({ label: p.title, href: `/${p.slug}` })),
		{ label: 'وبلاگ', href: '/blog' }
	]
};
mkdirSync(join(dir, 'pack'));
writeFileSync(join(dir, 'pack', 'pack.json'), JSON.stringify(pack));

const run = (args, input) => {
	const r = spawnSync(bin, args, { input, encoding: 'utf8' });
	if (r.status !== 0) throw new Error(`karb ${args[0]} failed: ${r.stderr}`);
};
run(['migrate', '--config', config]);
// The server reads it at start; its content is never read.
if (sample) writeFileSync(join(dir, 'data', 'sample-site'), 'e2e\n');
run(['pack', 'apply', '--config', config, '--pack', join(dir, 'pack')]);
run(['user', 'add', '--config', config, '--username', 'admin'], 'e2e-password-123\n');

const child = spawn(bin, ['serve', '--config', config], { stdio: 'inherit' });
const stop = () => child.kill('SIGTERM');
process.on('SIGTERM', stop);
process.on('SIGINT', stop);
child.on('exit', (code) => process.exit(code ?? 0));
