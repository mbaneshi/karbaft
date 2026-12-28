/** Whether a reload was already tried for a refused screen, for this browser tab. */
export function reloadedFor(screen: string) {
	const key = `karb.screens.reloaded.${screen}`;
	return {
		get: () => sessionStorage.getItem(key) === '1',
		set: () => sessionStorage.setItem(key, '1'),
		/** The screen drew: the next refusal may offer a reload again. */
		clear: () => sessionStorage.removeItem(key)
	};
}
