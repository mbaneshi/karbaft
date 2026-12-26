import { request } from './core';
import type { VersionInfo } from './site';

/**
 * `GET /v1/overview` (polish note 65): the dashboard home's site overview,
 * owner only. States, counts and times; never a secret, key or recipient.
 */
export type HealthLevel = 'healthy' | 'degraded' | 'critical';

export interface SiteOverview {
	health: {
		level: HealthLevel;
		/** The `/readyz` checks: `write_probe`, `migrations`, `audit`, `tasks`; `ok` when passing. */
		checks: { name: string; state: string }[];
	};
	version: VersionInfo;
	migrations: { applied: number; carried: number; last_version: number | null; last_at: string | null };
	backup: { last_at: string | null; overdue: boolean };
	services: {
		ai: { configured: boolean; providers: string[] };
		sms: { configured: boolean; providers: string[] };
		bale: { own_bot: boolean; linked: boolean };
		payments: { configured: boolean; test_mode: boolean };
	};
	outbox: { pending: number; failed: number; failed_24h: number; stuck: boolean; waiting_since: string | null };
	/** `unheard`: visitor requests arrive but no owner alert target is set. */
	alerts?: { unheard: boolean; no_provider?: boolean };
	/** Captured charges since `month_from`, the first day of this Jalali month. */
	spend: { month_from: string; month_rial: number };
	/** The one channel a morning brief queued now would use. */
	brief_channel?: 'bale' | 'sms' | 'none';
}

export const siteOverview = () => request<SiteOverview>('GET', '/v1/overview');
