/** Appointments: the screens' pure logic (no I/O): switches, their defaults and the hints about them. */

export { ENGINE_DEFAULTS, showValue, siteDefaultHint, withSiteHints, type Settings } from '$lib/switchHints';
import { ENGINE_DEFAULTS, type Settings } from '$lib/switchHints';

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** The owner's own choices in a stored row: a null field (as a pack seed writes it) is not a choice, it inherits. */
export function ownChoices(row: Settings): Settings {
	return Object.fromEntries(Object.entries(row).filter(([, v]) => v !== null && v !== undefined));
}

/** The row as the form shows it: every empty switch holds the engine's default, so the switch says what is in force. */
export function shownSettings(row: Settings): Settings {
	return { ...ENGINE_DEFAULTS, ...row, key: 'site' };
}

/** True when a switch is on its engine default and the row does not set it. */
export function inherits(name: string, current: Settings, row: Settings): boolean {
	return !(name in row) && same(current[name], ENGINE_DEFAULTS[name]);
}

/** What to save: the key, plus every switch the owner set (before) or changed (now); the rest stay empty so the engine default keeps applying. */
export function settingsPayload(current: Settings, row: Settings): Settings {
	const out: Settings = { key: 'site' };
	for (const [k, v] of Object.entries(current)) {
		if (k === 'key' || v === undefined || v === null) continue;
		if (k in row || !same(v, ENGINE_DEFAULTS[k])) out[k] = v;
	}
	return out;
}

/** The row without the switches the owner cleared (and left on the default): those no longer override. */
export function withoutCleared(row: Settings, current: Settings, cleared: string[]): Settings {
	const out = { ...row };
	for (const k of cleared) if (same(current[k], ENGINE_DEFAULTS[k])) delete out[k];
	return out;
}
