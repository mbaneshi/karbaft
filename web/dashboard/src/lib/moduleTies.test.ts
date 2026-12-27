import { describe, expect, it } from 'vitest';

/**
 * What the shared dashboard knows about a module: nothing. A module's screens, its words, its
 * menu entry and whatever it adjusts in a shared screen live in its own folder
 * (`routes/<module>/`: `menu.ts`, `adjust.ts`, `entity.ts`, `messages.ts`), found by a glob.
 * This test fails when shared code names a module id as a string, so a tie cannot creep back.
 * The few names that are not the module (a menu section called `shop`, a settings group called
 * `site`) are listed below, each with its reason; a listed name that is gone fails too.
 */

const manifests = import.meta.glob('../../../../crates/**/module.toml', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const MODULE_IDS = Object.values(manifests)
	.map((t) => /^id\s*=\s*"([^"]+)"/m.exec(t)?.[1])
	.filter((id): id is string => !!id);

/** Shared dashboard code: the library, the files at the top of `routes`, and the screens that are no one module's. */
const shared = import.meta.glob(
	[
		'./**/*.{ts,svelte}',
		'!./messages/**',
		'!./**/*.test.ts',
		'!./**/*.catalog.ts',
		'../routes/*.{ts,svelte}',
		'!../routes/*.test.ts',
		'../routes/e/**/*.{ts,svelte}',
		'../routes/modules/**/*.{ts,svelte}',
		'../routes/control/**/*.{ts,svelte}',
		'../routes/overview/**/*.{ts,svelte}',
		'!../routes/**/*.test.ts'
	],
	{ query: '?raw', import: 'default', eager: true }
) as Record<string, string>;

/** `file#id`: a string that equals a module id without naming the module. */
const NOT_THE_MODULE: Record<string, string> = {
	'./menu.ts#shop': 'a menu section called shop (the owner\'s shop screens), not the module',
	'./menu.ts#content': 'a menu section called content',
	'./menu.ts#site': 'a menu section called site',
	// Two REAL ties, left on purpose: the modules screen hides the kernel's own module and the
	// control-room module until it is on. They need a flag in what the server serves per module.
	'../routes/modules/+page.svelte#site': 'REAL TIE: hides the kernel\'s own module (needs a flag from the server)',
	'../routes/modules/+page.svelte#fleet': 'REAL TIE: hides the control-room module until it is on (needs a flag from the server)',
	'./components/frame/AppShell.svelte#content': 'the CSS grid area called content',
	'./widgets/outlineDom.ts#content': 'a block group called content',
	'../routes/e/menu.ts#content': 'a menu section called content',
	'./lessons/index.ts#site': 'a lesson group about the site',
	'./api/settings.ts#site': 'the settings group called site',
	'./api/storage.ts#site': 'the subject id of the site\'s own files',
	'./api/translations.ts#site': 'the settings group called site',
	'./widgets/Image.svelte#site': 'the subject id of the site\'s own files'
};

function ties(): string[] {
	const pattern = new RegExp(`['"\`](${MODULE_IDS.join('|')})['"\`]`, 'g');
	const out: string[] = [];
	for (const [file, text] of Object.entries(shared)) {
		for (const m of text.matchAll(pattern)) out.push(`${file}#${m[1]}`);
	}
	return [...new Set(out)].sort();
}

describe('the shared dashboard names no module', () => {
	it('found the modules and the shared files', () => {
		expect(MODULE_IDS.length).toBeGreaterThan(15);
		expect(MODULE_IDS).toContain('appointments');
		expect(Object.keys(shared).length).toBeGreaterThan(100);
	});

	it('writes no module id as a string outside the module\'s own folder', () => {
		expect(ties().filter((t) => !(t in NOT_THE_MODULE))).toEqual([]);
	});

	it('lists only names that are still there', () => {
		const found = new Set(ties());
		expect(Object.keys(NOT_THE_MODULE).filter((t) => !found.has(t))).toEqual([]);
	});
});
