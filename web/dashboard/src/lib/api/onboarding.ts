import { request } from './core';

/**
 * `GET /v1/onboarding` (#202): the owner's first-run checklist. Six steps in a
 * fixed order; `href` is a dashboard path without the `/admin` base. A skip is
 * the browser's own business, so the server only says which step may be skipped.
 */
export type StepKey = 'name' | 'contact' | 'logo' | 'privacy' | 'bale' | 'alerts' | 'phone' | 'first_product' | 'first_post' | 'sample_text' | 'booking_hours' | 'permit' | 'food_facts' | 'craft_facts' | 'delivery';

export interface OnboardingStep {
	key: StepKey;
	done: boolean;
	/**
	 * The content is there but not the owner's yet (#365): what a pack seeded,
	 * or a privacy text not confirmed. The owner edits it (`href`) or keeps it
	 * as it is (`confirmStep`).
	 */
	review?: boolean;
	href: string;
	skippable: boolean;
	/** Where the sample text is (`sample_text` only); an empty title is a settings screen, named by its `href`. */
	places?: { title: string; href: string }[];
}

export interface Onboarding {
	steps: OnboardingStep[];
	done: number;
	total: number;
}

export const onboarding = () => request<Onboarding>('GET', '/v1/onboarding');

/** The owner keeps a step's content as it is («همین بماند»); answers the new checklist. */
export const confirmStep = (key: StepKey) => request<Onboarding>('POST', `/v1/onboarding/confirm/${encodeURIComponent(key)}`);
