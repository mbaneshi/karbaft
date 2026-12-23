import { me } from '$lib/api/auth';
import { modules } from '$lib/api/modules';
import { allowed } from '$lib/menu';

/**
 * Whether this person can turn a visitor's message into a site request: only
 * on the control room (the fleet module is on) and with `fleet:request`.
 * Anything that cannot be read is a no.
 */
export async function mayRequestSite(): Promise<boolean> {
	try {
		const [mods, user] = await Promise.all([modules(), me()]);
		return mods.some((m) => m.id === 'fleet' && m.enabled) && allowed(user.perms, 'fleet:request');
	} catch {
		return false;
	}
}
