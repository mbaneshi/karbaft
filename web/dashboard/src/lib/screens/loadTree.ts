/** What draws a screen from its document, loaded only when its switch is on. */
export async function loadTree() {
	const [screens, tree, reads] = await Promise.all([import('./index'), import('$lib/view/ViewTree.svelte'), import('$lib/view/apiReads')]);
	return { SCREENS: screens.SCREENS, draws: screens.draws, fill: screens.fill, ViewTree: tree.default, apiReads: reads.apiReads };
}
