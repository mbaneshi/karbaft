/**
 * The page's own counting, put in the shape of the server's answer
 * (`crm.sales_numbers`), so the two can be held side by side while both exist.
 */
import type { EntityRow } from '$lib/types';
import type { Payment, StageChange } from '$lib/api/crm';
import { DAYS, WEEKS, atStage, bySource, commercial, conversions, daily, lastDays, totals, weekly } from './logic';

export interface Case {
	name: string;
	deals: EntityRow[];
	activities: EntityRow[] | null;
	payments: Payment[];
	changes: StageChange[];
}

export function answer(c: Case, now: Date, tz: string): Record<string, unknown> {
	const days = daily(c.activities ?? [], lastDays(now, tz, DAYS), tz);
	const t = totals(c.deals, days);
	const com = commercial(c.deals, c.activities, c.payments);
	const read = c.activities !== null;
	return {
		activities_read: read,
		commercial: {
			qualified: com.qualified,
			conversations: com.conversations,
			demos_prepared: com.demosPrepared,
			demos_presented: com.demosPresented,
			proposals: com.proposals,
			negotiations: com.negotiations,
			paying: com.paying,
			unverified: com.unverified,
			collected_rial: com.collectedRial,
			goal: com.goal,
			lost: com.lost,
			legacy: com.legacy,
			lost_reasons: com.lostReasons
		},
		stages: atStage(c.deals),
		conversion: conversions(c.changes),
		sources: bySource(c.deals, c.payments),
		totals: {
			open: t.open,
			with_demo: t.withDemo,
			won: t.won,
			won_value_rial: t.wonValueRial,
			lost: t.lost,
			goal: t.goal,
			contacts: read ? t.contacts : null,
			replies: read ? t.replies : null,
			reply_rate: read ? t.replyRate : null
		},
		days,
		weeks: weekly(c.activities ?? [], c.deals, now, tz, WEEKS)
	};
}

/** The answer cut into the two reads, as `sales_numbers.rs` cuts it. */
export function served(name: string, all: Record<string, unknown>): unknown {
	const { commercial: com, totals: t, stages, conversion, sources, days, weeks } = all as Record<string, never>;
	const pick = (from: Record<string, unknown>, keys: string[]) => Object.fromEntries(keys.map((k) => [k, from[k]]));
	if (name === 'crm.sales_activity')
		return {
			activity: { ...pick(com, ['demos_presented']), ...pick(t, ['contacts', 'replies', 'reply_rate']) },
			days,
			weeks
		};
	const { legacy, lost_reasons } = com as Record<string, unknown>;
	return {
		numbers: {
			since: '2026-12-22T00:00:00.000Z',
			...pick(com, ['qualified', 'conversations', 'demos_prepared', 'proposals', 'negotiations', 'paying', 'unverified', 'collected_rial', 'goal', 'lost']),
			...pick(t, ['open', 'with_demo', 'won', 'won_value_rial'])
		},
		stages: Object.entries(stages as Record<string, number>).map(([stage, count]) => ({ stage, count })),
		legacy,
		lost_reasons,
		conversion,
		sources,
		weeks: (weeks as { week: string; won: number }[]).map(({ week, won }) => ({ week, won }))
	};
}
