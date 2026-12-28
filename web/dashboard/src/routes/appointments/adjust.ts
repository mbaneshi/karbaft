import { runCommand } from '$lib/api/commands';
import type { ModuleInfo } from '$lib/types';
import { withProviderWord } from './providerWord';

/**
 * The booking module's titles carry the site's own word for whom a booking is with. Read only
 * when the module is on; `find_slots` with no service is the read a visitor may run too, so every
 * signed-in role gets the word, and without it the panel keeps the served titles.
 */
export async function adjust(mods: ModuleInfo[]): Promise<ModuleInfo[]> {
	if (!mods.some((m) => m.id === 'appointments' && m.enabled)) return mods;
	const word = await runCommand<{ provider_label?: string }>('appointment.find_slots', {}, { read: true }).then(
		(r) => r?.provider_label,
		() => undefined
	);
	return withProviderWord(mods, word);
}
