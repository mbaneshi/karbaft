import { modules } from '$lib/api/modules';
import type { ModuleInfo } from '$lib/types';

/** The kernel is always on and not listed; the control room's module only where it is already on. */
const shown = (m: ModuleInfo) => m.id !== 'site' && (m.id !== 'fleet' || m.enabled);

export const listParts = async () => (await modules()).filter(shown);
