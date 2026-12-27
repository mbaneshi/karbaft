import { withProviderWord } from '$lib/providerWord';
import { runCommand } from './commands';
import { forgetKept, keepUntilWrite, request } from './core';
import type { ModuleInfo } from '$lib/types';

async function load(): Promise<ModuleInfo[]> {
	const mods = await request<ModuleInfo[]>('GET', '/v1/modules');
	if (!Array.isArray(mods) || !mods.some((m) => m.id === 'appointments' && m.enabled)) return mods;
	// `find_slots` with no service is the read a visitor may run too, so every
	// signed-in role gets the word; without it the panel keeps the served titles.
	const word = await runCommand<{ provider_label?: string }>('appointment.find_slots', {}, { read: true }).then(
		(r) => r?.provider_label,
		() => undefined
	);
	return withProviderWord(mods, word);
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
