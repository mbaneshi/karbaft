import { forgetKept, keepUntilWrite, request } from './core';
import type { ModuleInfo } from '$lib/types';

/**
 * A module's own folder may say how the served module list is adjusted for this site:
 * `routes/<module>/adjust.ts` exports `adjust(mods)`. The shared dashboard names no module.
 */
const adjusters = import.meta.glob<{ adjust: (mods: ModuleInfo[]) => Promise<ModuleInfo[]> }>('../../routes/*/adjust.ts', {
	eager: true
});

async function load(): Promise<ModuleInfo[]> {
	let mods = await request<ModuleInfo[]>('GET', '/v1/modules');
	if (!Array.isArray(mods)) return mods;
	for (const { adjust } of Object.values(adjusters)) mods = await adjust(mods);
	return mods;
}

/** Drop the kept answer: for a test that serves another list, and wherever the site changes under the page. */
export const forgetModules = () => forgetKept('modules');

/**
 * The site's modules. A page asks for them from many parts (the menu, a screen, a widget); the
 * answer is a quarter of a megabyte, so it is asked for ONCE and every part gets a copy of it,
 * until something is written (a module switched on or off, a sign-in, a setting) or a part says
 * `fresh`.
 */
export const modules = (options?: { fresh?: boolean }): Promise<ModuleInfo[]> => {
	if (options?.fresh) forgetModules();
	return keepUntilWrite('modules', load);
};
