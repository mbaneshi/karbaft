import { request } from './core';

/**
 * `GET /v1/onboarding` (#202): the owner's first-run checklist. Six steps in a
 * fixed order; `href` is a dashboard path without the `/admin` base. A skip is
 * the browser's own business, so the server only says which step may be skipped.
 */
export type StepKey = 'name' | 'contact' | 'logo' | 'privacy' | 'bale' | 'first_post';

export interface OnboardingStep {
	key: StepKey;
	done: boolean;
	href: string;
	skippable: boolean;
}

export interface Onboarding {
	steps: OnboardingStep[];
	done: number;
	total: number;
}

export const onboarding = () => request<Onboarding>('GET', '/v1/onboarding');
