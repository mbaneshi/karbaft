import type { StepKey } from '$lib/api/onboarding';

/**
 * What the first-run checklist remembers, and only in this browser: the steps
 * the owner said they do not need, whether the finished line was shown, and
 * «بعداً» for this session. Every function tolerates missing or damaged
 * storage (private mode, a value that is not JSON) and never throws.
 */
export const SKIPPED_KEY = 'karb.onboarding.skipped';
export const CHEERED_KEY = 'karb.onboarding.cheered';
export const LATER_KEY = 'karb.onboarding.later';

const KEYS: StepKey[] = ['name', 'contact', 'logo', 'privacy', 'bale', 'alerts', 'phone', 'first_product', 'first_post', 'sample_text', 'booking_hours', 'permit', 'food_facts', 'craft_facts', 'delivery'];

function read(area: 'localStorage' | 'sessionStorage', key: string): string | null {
	try {
		return globalThis[area].getItem(key);
	} catch {
		return null;
	}
}

function write(area: 'localStorage' | 'sessionStorage', key: string, value: string | null) {
	try {
		if (value === null) globalThis[area].removeItem(key);
		else globalThis[area].setItem(key, value);
	} catch {
		// Storage is unavailable: the choice lasts until the page closes, nothing more.
	}
}

export function skipped(): StepKey[] {
	try {
		const raw = JSON.parse(read('localStorage', SKIPPED_KEY) ?? '[]');
		return Array.isArray(raw) ? KEYS.filter((k) => raw.includes(k)) : [];
	} catch {
		return [];
	}
}

export function skip(key: StepKey): void {
	const now = skipped();
	if (!now.includes(key)) write('localStorage', SKIPPED_KEY, JSON.stringify([...now, key]));
}

export const isLater = (): boolean => read('sessionStorage', LATER_KEY) === '1';
export const later = (): void => write('sessionStorage', LATER_KEY, '1');
export const cheered = (): boolean => read('localStorage', CHEERED_KEY) === '1';
export const setCheered = (on: boolean): void => write('localStorage', CHEERED_KEY, on ? '1' : null);
