/**
 * The visit reports a screen document can read by name over the address's
 * range (`from`, `to`): the call, the parts its panels name, and the words
 * filled in from the range and the answer. A page over one of these reads has
 * no code of its own.
 */
import { clicks, devices, pages, type ClickRow, type Count, type Devices, type PageRow, type Report as Rows } from '$lib/api/bazdid';
import type { RankingData } from '$lib/components/patterns/ReportPanel.data';
import { BAZDID } from '$lib/messages/bazdid';
import { browserLabel, deviceLabel, moreNote, osLabel, pathLabel, screenLabel } from './labels';
import { query, rangeText, type BazdidRange } from './range';

export interface Report<T = any> {
	read(range: BazdidRange): Promise<T>;
	parts(data: T | null): object;
	args(data: T | null, range: BazdidRange): Record<string, unknown>;
}

const report = <T>(r: Report<T>) => r;

const ranking = (rows: Count[], keyLabel: string, label: (k: string) => string, chart: 'bar' | 'donut' = 'bar'): RankingData => ({
	shape: 'ranking',
	chart,
	keyLabel,
	measures: [
		{ key: 'views', label: BAZDID.views },
		{ key: 'visitors', label: BAZDID.visitors }
	],
	rows: rows.map((c) => ({ key: c.key, label: label(c.key), values: { views: c.views, visitors: c.visitors } }))
});

export const REPORTS: Record<string, Report> = {
	'bazdid.pages': report<Rows<PageRow>>({
		read: (r) => pages(query(r, { limit: 200 })),
		parts: (d) => ({
			rows: d && {
				shape: 'ranking',
				keyLabel: BAZDID.page,
				measures: [
					{ key: 'views', label: BAZDID.views },
					{ key: 'visitors', label: BAZDID.visitors },
					{ key: 'avg_seconds', label: BAZDID.avgTime, format: 'duration' },
					{ key: 'entries', label: BAZDID.entries },
					{ key: 'exits', label: BAZDID.exits }
				],
				rows: d.rows.map((p) => ({
					key: p.path,
					label: pathLabel(p.path),
					values: { views: p.views, visitors: p.visitors, avg_seconds: p.avg_seconds, entries: p.entries, exits: p.exits }
				}))
			}
		}),
		args: (d, r) => ({ caption: rangeText(r), note: moreNote(d?.more) })
	}),
	'bazdid.clicks': report<Rows<ClickRow>>({
		read: (r) => clicks(query(r, { limit: 200 })),
		parts: (d) => ({
			rows: d && {
				shape: 'ranking',
				keyLabel: BAZDID.target,
				dimensions: [
					{ key: 'kind', label: BAZDID.kind },
					{ key: 'path', label: BAZDID.page }
				],
				measures: [{ key: 'clicks', label: BAZDID.clicks }],
				rows: d.rows.map((c) => ({
					key: `${c.kind}|${c.path}|${c.target}`,
					label: c.kind === 'link' ? pathLabel(c.target) : c.target,
					values: { clicks: c.clicks },
					text: { kind: BAZDID.clickKind[c.kind], path: pathLabel(c.path) }
				}))
			}
		}),
		args: (d, r) => ({ caption: rangeText(r), note: moreNote(d?.more), emptyText: `${BAZDID.emptyClicks} ${BAZDID.emptyWhy}` })
	}),
	'bazdid.devices': report<Devices>({
		read: (r) => devices(query(r)),
		parts: (d) => ({
			classes: d && ranking(d.classes, BAZDID.deviceClasses, deviceLabel, 'donut'),
			os: d && ranking(d.os, BAZDID.os, osLabel),
			browsers: d && ranking(d.browsers, BAZDID.browsers, browserLabel),
			screens: d && ranking(d.screens, BAZDID.screens, screenLabel)
		}),
		args: (_, r) => {
			const caption = rangeText(r);
			return { classesCaption: caption, osCaption: caption, browsersCaption: caption, screensCaption: caption };
		}
	})
};
