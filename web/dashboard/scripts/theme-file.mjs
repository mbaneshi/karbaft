// @ts-nocheck -- a Node test helper; the dashboard tsconfig has no Node types.
// Reads one file of the default theme (themes/default/) as text, for the
// tests that run what the public site ships (Vite refuses to import a file
// from outside the dashboard).
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');

/** @param {string} name e.g. `base.html` */
export const themeFile = (name) => readFileSync(join(ROOT, 'themes/default', name), 'utf8');
