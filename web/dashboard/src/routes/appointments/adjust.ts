import { runCommand } from '$lib/api/commands';
import type { ModuleInfo } from '$lib/types';
import { withProviderWord } from './providerWord';

/**
 * The booking module's titles carry the site's own word for whom a booking is with. Read only
 * when the module is on; `find_slots` with no service is the read a visitor may run too, so every
 * signed-in role gets the word, and without it the panel keeps the served titles.
 *
 * The frame draws nothing until the module list is ready, so it waits WORD_WAIT_MS for the word and
 * no longer: a word that comes later is dropped and is there at the next load.
 */
export const WORD_WAIT_MS = 1000;

export async function adjust(mods: ModuleInfo[]): Promise<ModuleInfo[]> {
	if (!mods.some((m) => m.id === 'appointments' && m.enabled)) return mods;
	const word = await Promise.race([
		runCommand<{ provider_label?: string }>('appointment.find_slots', {}, { read: true }).then(
			(r) => r?.provider_label,
			() => undefined
		),
		new Promise<undefined>((done) => setTimeout(done, WORD_WAIT_MS))
	]);
	return withProviderWord(mods, word);
}
