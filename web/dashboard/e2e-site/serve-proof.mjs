// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Starts one `karb serve` for a proof site (UI primitives stage 5e, #670): a
// fresh data dir with no `themes/active` (no theme package), one of the two
// proof packs applied as it is, then serve.
// Usage: KARB_BIN=<path to karb> node e2e-site/serve-proof.mjs <storefront|houshkar|dental> <port>
// The proof packs are test fixtures: crates/server/tests/fixtures/proof/<name>/.
// `dental` is the shipped pack (phone.spec.ts), with an admin user: that spec
// switches settings on, so it has a site of its own.

import { spawn, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const [name, port] = process.argv.slice(2);
const bin = process.env.KARB_BIN;
if (!bin) throw new Error('set KARB_BIN to the karb binary');
if (!['storefront', 'houshkar', 'dental'].includes(name) || !/^\d+$/.test(port ?? '')) {
	throw new Error('usage: serve-proof.mjs <storefront|houshkar|dental> <port>');
}

const dir = join(tmpdir(), 'karb-site-e2e', `proof-${name}-${port}`);
rmSync(dir, { recursive: true, force: true });
mkdirSync(join(dir, 'data'), { recursive: true });
const config = join(dir, 'site.toml');
writeFileSync(
	config,
	`data_dir = "${join(dir, 'data')}"\nbind = "127.0.0.1:${port}"\nbase_url = "http://127.0.0.1:${port}/"\n`
);
const from = join(ROOT, name === 'dental' ? 'packs' : 'crates/server/tests/fixtures/proof', name);
cpSync(from, join(dir, 'pack'), { recursive: true });
if (name === 'houshkar') {
	// The footer's trust seal loads its image from the seal's own host; the
	// suite runs offline and any request that leaves the site fails a test,
	// so this copy drops the seal (chrome, the same in both versions).
	const file = join(dir, 'pack', 'pack.json');
	const pack = JSON.parse(readFileSync(file, 'utf8'));
	delete pack.chrome.footer_enamad_id;
	delete pack.chrome.footer_enamad_code;
	writeFileSync(file, JSON.stringify(pack));
}

const run = (args, input) => {
	const r = spawnSync(bin, args, { input, encoding: 'utf8' });
	if (r.status !== 0) throw new Error(`karb ${args[0]} failed: ${r.stderr}`);
};
run(['migrate', '--config', config]);
run(['pack', 'apply', '--config', config, '--pack', join(dir, 'pack')]);
if (name === 'dental') run(['user', 'add', '--config', config, '--username', 'admin'], 'e2e-password-123\n');
if (existsSync(join(dir, 'data', 'themes', 'active'))) throw new Error('a theme package is present');

const child = spawn(bin, ['serve', '--config', config], { stdio: 'inherit' });
const stop = () => child.kill('SIGTERM');
process.on('SIGTERM', stop);
process.on('SIGINT', stop);
child.on('exit', (code) => process.exit(code ?? 0));
