import { request } from './core';
import type { ModuleInfo } from '$lib/types';

/**
 * A module's own folder may say how the served module list is adjusted for this site:
 * `routes/<module>/adjust.ts` exports `adjust(mods)`. The shared dashboard names no module.
 */
const adjusters = import.meta.glob<{ adjust: (mods: ModuleInfo[]) => Promise<ModuleInfo[]> }>('../../routes/*/adjust.ts', {
	eager: true
});

export const modules = async (): Promise<ModuleInfo[]> => {
	let mods = await request<ModuleInfo[]>('GET', '/v1/modules');
	if (!Array.isArray(mods)) return mods;
	for (const { adjust } of Object.values(adjusters)) mods = await adjust(mods);
	return mods;
};
