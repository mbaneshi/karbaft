// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Starts one `karb serve` for the shop pages (shop step 1): a fresh data
// dir, the mobile-shop pack applied as it is from `packs/mobile-shop`
// (its product pictures in `media/` are uploaded by the apply), then serve.
// Usage: KARB_BIN=<path to karb> node e2e-site/serve-shop.mjs <port>
// The data dir is `$TMPDIR/karb-site-e2e/shop`, where user.mjs finds it.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const port = process.argv[2];
const bin = process.env.KARB_BIN;
if (!bin) throw new Error('set KARB_BIN to the karb binary');
if (!/^\d+$/.test(port ?? '')) throw new Error('usage: serve-shop.mjs <port>');

const dir = join(tmpdir(), 'karb-site-e2e', 'shop');
rmSync(dir, { recursive: true, force: true });
mkdirSync(join(dir, 'data'), { recursive: true });
const config = join(dir, 'site.toml');
writeFileSync(
	config,
	`data_dir = "${join(dir, 'data')}"\nbind = "127.0.0.1:${port}"\nbase_url = "http://127.0.0.1:${port}/"\n`
);
const vars = join(dir, 'vars');
writeFileSync(vars, 'business_name=موبایل نمونه\ncity=شیراز\n');

const run = (args) => {
	const r = spawnSync(bin, args, { encoding: 'utf8' });
	if (r.status !== 0) throw new Error(`karb ${args[0]} failed: ${r.stderr}`);
};
run(['migrate', '--config', config]);
run(['pack', 'apply', '--config', config, '--pack', join(ROOT, 'packs', 'mobile-shop'), '--vars', vars, '--demo']);

const child = spawn(bin, ['serve', '--config', config], { stdio: 'inherit' });
const stop = () => child.kill('SIGTERM');
process.on('SIGTERM', stop);
process.on('SIGINT', stop);
child.on('exit', (code) => process.exit(code ?? 0));
