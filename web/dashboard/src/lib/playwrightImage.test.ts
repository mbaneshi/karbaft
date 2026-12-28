import { expect, it } from 'vitest';
import lock from '../../pnpm-lock.yaml?raw';

// The project has no Node types: reach `fs` through the runtime.
const { readFileSync } = (globalThis as unknown as { process: { getBuiltinModule(id: string): unknown } }).process.getBuiltinModule('node:fs') as {
	readFileSync(path: string, encoding: 'utf8'): string;
};

/** CI's browser image holds the browsers of one Playwright version only. */
it("CI's Playwright image is of the installed Playwright version", () => {
	const ci = readFileSync('../../.github/workflows/ci.yml', 'utf8');
	const installed = /^ {2}'@playwright\/test@([\d.]+)':/m.exec(lock)?.[1];
	const images = [...ci.matchAll(/mcr\.microsoft\.com\/playwright:v([\d.]+)-/g)].map((m) => m[1]);
	expect(images.length).toBeGreaterThan(0);
	expect(images).toEqual(images.map(() => installed));
});
