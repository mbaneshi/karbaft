// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Adds an admin user to a conformance site (written by serve.mjs) through the
// `karb` binary, with a password made at run time from the process id and
// the clock, so no credential is written in a test.

import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export function addAdmin(brand) {
	const bin = process.env.KARB_BIN;
	if (!bin) throw new Error('set KARB_BIN to the karb binary');
	const stamp = `${process.pid}-${Date.now().toString(36)}`;
	const username = `e2e-${stamp}`;
	const password = `p${stamp}-${process.hrtime.bigint().toString(36)}`;
	const config = join(tmpdir(), 'karb-site-e2e', brand, 'site.toml');
	const r = spawnSync(bin, ['user', 'add', '--config', config, '--username', username], {
		input: `${password}\n`,
		encoding: 'utf8'
	});
	if (r.status !== 0) throw new Error(`karb user add failed: ${r.stderr}`);
	return { username, password };
}
