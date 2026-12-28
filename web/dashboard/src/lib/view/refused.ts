import { version } from '$app/environment';

/**
 * Whether a reload was already tried for a refused screen, in this tab and
 * with this build of the dashboard. Nothing clears it: a newer build is a new
 * answer, and the same build that fails again names the screen. A browser that
 * refuses storage answers "not tried". Only the refused state calls this, so a
 * screen that draws never touches storage.
 */
export function reloadedFor(screen: string) {
	const key = `karb.screens.reloaded.${screen}`;
	return {
		get: () => {
			try {
				return sessionStorage.getItem(key) === version;
			} catch {
				return false;
			}
		},
		set: () => {
			try {
				sessionStorage.setItem(key, version);
			} catch {
				/* refused storage: the reload happens all the same */
			}
		}
	};
}
