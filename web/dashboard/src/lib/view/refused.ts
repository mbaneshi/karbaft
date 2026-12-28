import { version } from '$app/environment';

/**
 * Whether a reload was already tried for a refused screen, in this tab and
 * with this build of the dashboard. Nothing clears it: a newer build is a new
 * answer, and the same build that fails again names the screen. A browser that
 * cannot keep the mark answers "tried", so the screen is named at once and the
 * reload is not offered for ever. Only the refused state calls this, so a
 * screen that draws never touches storage.
 */
export function reloadedFor(screen: string) {
	const key = `karb.screens.reloaded.${screen}`;
	return {
		get: () => {
			try {
				const was = sessionStorage.getItem(key);
				// writing what is there asks whether a mark can be kept at all
				sessionStorage.setItem(key, was ?? '');
				return was === version;
			} catch {
				return true;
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
