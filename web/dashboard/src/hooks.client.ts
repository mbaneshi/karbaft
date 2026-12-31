import { loadTree } from '$lib/screens/loadTree';
import { treeAt } from '$lib/screens/switch';

/**
 * A page that draws from its document needs more than its own files. Ask for
 * that as the program starts, beside them, and not after they have run: one
 * wait less on a slow line. A failure is said by the page, which asks again.
 */
if (treeAt(location.pathname)) void loadTree().catch(() => {});
