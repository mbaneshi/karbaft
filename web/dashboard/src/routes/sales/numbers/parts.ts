/**
 * The two answers of the sales numbers as what the screen document's views
 * name: single numbers as they are, rows as plain tables in their own order.
 */
import type { EntityInfo } from '$lib/types';
import type { TableData } from '$lib/components/patterns/ReportPanel.data';
import { jalaliDay } from '$lib/jalali';
import { enumLabels } from '../../crm/data';
import { shownStages, stageLabel } from '../../crm/logic';
import { CRM } from '../../crm/messages';
import { SALES } from '../messages';
import type { ActivityNumbers, Counts, DealNumbers } from './reads';

type Row = TableData['rows'][number];
const table = (keyLabel: string, columns: [string, string][], rows: Row[]): TableData => ({ shape: 'table', keyLabel, measures: columns.map(([key, label]) => ({ key, label })), rows });
const newestFirst = <T>(rows: T[]) => [...rows].reverse();

/**
 * `heard`: the activities answered too. The server counts conversations from
 * activities whatever the person may read, so without them the number is unknown.
 */
export function dealParts(d: DealNumbers, info: EntityInfo | undefined, heard: boolean) {
	const labels = enumLabels(info, 'stage');
	const sources = enumLabels(info, 'acquisition_source');
	const stage = (s: string) => stageLabel(labels, s, CRM.legacyMark);
	const now = Object.fromEntries(d.stages.map((s) => [s.stage, s.count]));
	const count: [string, string][] = [['count', SALES.colDeals]];
	return {
		...d.numbers,
		conversations: heard ? d.numbers.conversations : null,
		stages: table(SALES.colStage, count, shownStages((s) => now[s]).map((s) => ({ key: s, label: stage(s), values: { count: now[s] ?? null } }))),
		legacy: table(SALES.colStage, count, d.legacy.map((l) => ({ key: l.stage, label: stage(l.stage), values: { count: l.count } }))),
		// Most frequent first; equal counts in the Persian alphabet.
		lost_reasons: table(
			SALES.colReason,
			count,
			[...d.lost_reasons]
				.sort((a, b) => b.count - a.count || a.reason.localeCompare(b.reason, 'fa'))
				.map((r) => ({ key: r.reason, label: r.reason || SALES.noReason, values: { count: r.count } }))
		),
		// A step nobody entered says nothing about who moves on.
		conversion: table(
			SALES.colStage,
			[['moved', SALES.colMoved], ['entered', SALES.colEntered]],
			d.conversion.map((c) => ({ key: c.from, label: `${stage(c.from)} ← ${stage(c.to)}`, values: { moved: c.entered === 0 ? null : c.moved, entered: c.entered } }))
		),
		sources: table(
			SALES.colSource,
			[['deals', SALES.colDeals], ['paying', SALES.colPaying]],
			d.sources.map((s) => ({ key: s.source, label: sources[s.source] ?? s.source, values: { deals: s.deals, paying: s.paying } }))
		),
		weeks: table(SALES.colWeek, [['won', SALES.colWon]], newestFirst(d.weeks).map((w) => ({ key: w.week, label: jalaliDay(w.week), values: { won: w.won } })))
	};
}

export function activityParts(a: ActivityNumbers) {
	const columns: [string, string][] = [['calls', SALES.colCalls], ['messages', SALES.colMessages], ['replies', SALES.colReplies], ['demos', SALES.colDemos]];
	const row = (day: string, c: Counts): Row => ({ key: day, label: jalaliDay(day), values: { calls: c.calls, messages: c.messages, replies: c.replies, demos: c.demos } });
	const rate = a.activity.reply_rate;
	return {
		...a.activity,
		reply_rate: rate === null ? null : rate / 100,
		days: table(SALES.colDay, columns, newestFirst(a.days).map((d) => row(d.day, d))),
		weeks: table(SALES.colWeek, columns, newestFirst(a.weeks).map((w) => row(w.week, w)))
	};
}
