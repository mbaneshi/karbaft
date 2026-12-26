import type { ModuleInfo } from '$lib/types';

/** Whether the panel opens a module's screens: switched on, or locked with rows still the owner's to read. */
export const usable = (m: ModuleInfo): boolean => m.enabled || !!m.locked?.readable;

/** Whether those screens only read: the site is not entitled to write. */
export const readOnly = (m: ModuleInfo): boolean => !!m.locked?.readable && (!m.enabled || !!m.locked.ended_at);
