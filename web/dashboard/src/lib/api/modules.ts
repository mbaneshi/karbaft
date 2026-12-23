import { withProviderWord } from '$lib/providerWord';
import { runCommand } from './commands';
import { request } from './core';
import type { ModuleInfo } from '$lib/types';

export const modules = async (): Promise<ModuleInfo[]> => {
	const mods = await request<ModuleInfo[]>('GET', '/v1/modules');
	if (!Array.isArray(mods) || !mods.some((m) => m.id === 'appointments' && m.enabled)) return mods;
	// `find_slots` with no service is the read a visitor may run too, so every
	// signed-in role gets the word; without it the panel keeps the served titles.
	const word = await runCommand<{ provider_label?: string }>('appointment.find_slots', {}).then(
		(r) => r?.provider_label,
		() => undefined
	);
	return withProviderWord(mods, word);
};
