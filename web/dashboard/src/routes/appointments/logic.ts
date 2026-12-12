/** Appointments: the screens' pure logic (no I/O): switches, their defaults and the hints about them. */
import { faDigits } from '$lib/components/digits';
import type { FieldSchema, ObjectSchema } from '$lib/types';
import { SWITCHES } from './messages';

export type Settings = Record<string, unknown>;

/** The engine's defaults, mirroring `switches::resolve` in the Rust module. */
export const ENGINE_DEFAULTS: Settings = {
	online: true,
	sms_code: true,
	confirmation: 'auto',
	payment: 'none',
	any_provider: true,
	assignment: 'earliest',
	location_modes: ['in_person'],
	buffer_before_min: 0,
	buffer_after_min: 0,
	min_notice_min: 120,
	horizon_days: 30,
	hold_min: 10,
	closed_weekdays: ['fri'],
	self_cancel: true,
	cancel_window_hours: 24,
	reminder: true,
	reminder_hour: 18,
	owner_alert: 'both',
	max_future_with_code: 3,
	max_future_without_code: 1
};

/** A value in words: switches as «روشن»/«خاموش», choices by their Persian label, numbers in Persian digits. */
export function showValue(v: unknown, field?: FieldSchema): string {
	if (typeof v === 'boolean') return v ? SWITCHES.on : SWITCHES.off_;
	if (typeof v === 'number') return faDigits(v);
	if (Array.isArray(v)) return v.length ? v.map((x) => showValue(x, field?.items)).join('، ') : '—';
	if (typeof v === 'string') {
		const i = field?.enum?.indexOf(v) ?? -1;
		return (i >= 0 && field?.['x-labels']?.[i]) || v;
	}
	return '—';
}

/**
 * What a service or provider form says under an empty override: the value it
 * inherits, from the site's switches or else the engine's own default.
 * `undefined` for a field that is not a switch.
 */
export function siteDefaultHint(field: string, settings: Settings, schema?: ObjectSchema): string | undefined {
	const f = schema?.properties?.[field];
	if (field === 'start_step_min') return `${SWITCHES.siteDefault}: ${SWITCHES.sameAsDuration}`;
	const v = settings[field] ?? ENGINE_DEFAULTS[field];
	if (v === undefined || v === null) return undefined;
	return `${SWITCHES.siteDefault}: ${showValue(v, f)}`;
}

/** A service or provider schema whose switch fields carry the inherited-value hint. */
export function withSiteHints(schema: ObjectSchema, settings: Settings): ObjectSchema {
	const properties = Object.fromEntries(
		Object.entries(schema.properties ?? {}).map(([k, f]) => {
			const hint = siteDefaultHint(k, settings, schema);
			return [k, hint && k in ENGINE_DEFAULTS ? { ...f, 'x-hint': [f['x-hint'], hint].filter(Boolean).join(' ') } : f];
		})
	);
	return { ...schema, properties };
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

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
