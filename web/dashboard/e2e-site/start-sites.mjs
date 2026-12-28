// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Global setup of the public-site suite: starts every conformance site
// (`metadata.sites` of playwright.site.config.ts), at most as many at once as
// there are workers, and returns the teardown that stops them. Playwright's
// own `webServer` starts its entries one after another.

import { spawn } from 'node:child_process';
import { connect } from 'node:net';
import { dirname, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const DASHBOARD = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const TIMEOUT = 60_000;

/** Each site is a process group of its own: the node helper and its `karb serve`. */
const running = new Set();

const signal = (site, name) => {
	try {
		process.kill(-site.child.pid, name);
	} catch {
		// The group is gone.
	}
};

async function stopAll() {
	await Promise.all(
		[...running].map(async (site) => {
			signal(site, 'SIGTERM');
			const late = setTimeout(() => signal(site, 'SIGKILL'), 5_000);
			await site.closed;
			clearTimeout(late);
		})
	);
}

const taken = (port) =>
	new Promise((done) => {
		const socket = connect(port, '127.0.0.1');
		socket.once('connect', () => (socket.destroy(), done(true)));
		socket.once('error', () => done(false));
	});

async function start({ args, port }, failed) {
	const name = `${args.join(' ')} (port ${port})`;
	// An answer from an older server would pass for this one.
	if (await taken(port)) throw new Error(`site did not come up: ${name}: the port is already in use`);
	if (failed.signal.aborted) return;
	const child = spawn(process.execPath, args, { cwd: DASHBOARD, detached: true, stdio: ['ignore', 'ignore', 'pipe'] });
	const last = [];
	createInterface({ input: child.stderr }).on('line', (line) => {
		process.stderr.write(`[WebServer] ${line}\n`);
		last.push(line);
		if (last.length > 20) last.shift();
	});
	const site = { child, ended: null };
	site.closed = new Promise((done) => {
		child.once('error', (error) => (last.push(String(error)), (site.ended = 'did not start'), done()));
		child.once('close', (code, by) => ((site.ended = `ended with ${by ?? `code ${code}`}`), done()));
	}).then(() => running.delete(site));
	running.add(site);

	const until = Date.now() + TIMEOUT;
	while (!failed.signal.aborted) {
		if (site.ended) throw new Error(`site did not come up: ${name}: it ${site.ended}\n${last.join('\n')}`);
		try {
			const response = await fetch(`http://127.0.0.1:${port}/`, { redirect: 'manual', signal: AbortSignal.timeout(2_000) });
			if (response.status < 404) return;
		} catch {
			// Not listening yet.
		}
		if (Date.now() > until) throw new Error(`site did not come up: ${name}: no answer in ${TIMEOUT / 1000} s\n${last.join('\n')}`);
		await new Promise((done) => setTimeout(done, 100));
	}
}

export default async function startSites(config) {
	const queue = [...config.metadata.sites];
	const failed = new AbortController();
	// The groups are detached, so nothing else ends them if this process does.
	process.once('exit', () => running.forEach((site) => signal(site, 'SIGKILL')));
	for (const name of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
		process.once(name, () => stopAll().then(() => process.exit(1)));
	}
	const lanes = Array.from({ length: Math.max(1, config.workers) }, async () => {
		while (queue.length && !failed.signal.aborted) {
			try {
				await start(queue.shift(), failed);
			} catch (error) {
				failed.abort();
				throw error;
			}
		}
	});
	const results = await Promise.allSettled(lanes);
	const broken = results.find((r) => r.status === 'rejected');
	if (broken) {
		await stopAll();
		throw broken.reason;
	}
	return stopAll;
}
