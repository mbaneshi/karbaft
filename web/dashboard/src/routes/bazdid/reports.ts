/**
 * The visit reports a screen document can read by name (the ranged ones over
 * the address's `from` and `to`): the call, the parts its panels name, and the words
 * filled in from the range and the answer; a document takes those it declares.
 * A page over these reads has no code of its own.
 */
import { clicks, devices, live, pages, paths, places, type ClickRow, type Count, type Devices, type Live, type PageRow, type Paths, type PlaceRow, type Report as Rows } from '$lib/api/bazdid';
import type { RankingData } from '$lib/components/patterns/ReportPanel.data';
import { provinceName } from '$lib/components/data/choropleth';
import { faDigits } from '$lib/components/digits';
import { jalali } from '$lib/jalali';
import { BAZDID } from '$lib/messages/bazdid';
import { browserLabel, countryName, deviceLabel, moreNote, osLabel, pathLabel, placeLabel, screenLabel } from './labels';
import { query, rangeText, type BazdidRange } from './range';

export interface Report<T = any> {
	read(range: BazdidRange): Promise<T>;
	parts(data: T | null): object;
	/** `following`: a document with `follow` is being asked again (the tab is visible). */
	args(data: T | null, range: BazdidRange, following: boolean): Record<string, unknown>;
}

const report = <T>(r: Report<T>) => r;

/** «۱۲ دقیقه پیش» from two ISO times; empty when either is missing. */
export function ago(then: string | null | undefined, now: string): string {
	if (!then) return '';
	const ms = Date.parse(now) - Date.parse(then);
	if (Number.isNaN(ms)) return '';
	const min = Math.floor(Math.max(0, ms) / 60_000);
	if (min < 1) return BAZDID.ago.now;
	if (min < 60) return BAZDID.ago.minutes(faDigits(min));
	const h = Math.floor(min / 60);
	if (h < 24) return BAZDID.ago.hours(faDigits(h));
	return BAZDID.ago.days(faDigits(Math.floor(h / 24)));
}

const lastVisit = (d: Live) => {
	const last = ago(d.last_seen, d.at);
	return last ? BAZDID.lastVisit(last) : BAZDID.noVisitYet;
};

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

/** The pages most visits began or ended on; those nobody did are left out. */
const ends = (rows: PageRow[], key: 'entries' | 'exits', label: string): RankingData => ({
	shape: 'ranking',
	keyLabel: BAZDID.page,
	measures: [{ key, label }],
	rows: rows.filter((p) => p[key] > 0).map((p) => ({ key: p.path, label: pathLabel(p.path), values: { [key]: p[key] } })),
	top: 5
});
const noPaths = () => `${BAZDID.emptyPaths} ${BAZDID.emptyWhy}`;

export const REPORTS: Record<string, Report> = {
	'bazdid.live': report<Live>({
		read: () => live(),
		parts: (d) => ({
			visitors: d?.visitors,
			last_seen: d?.last_seen,
			at: d?.at,
			updated: d ? BAZDID.liveAt(jalali(d.at)) : undefined,
			last_text: d ? lastVisit(d) : undefined,
			empty_text: d ? `${lastVisit(d)} ${BAZDID.liveWhy}` : BAZDID.liveWhy,
			pages: d && {
				shape: 'ranking',
				chart: 'none',
				keyLabel: BAZDID.page,
				measures: [{ key: 'visitors', label: BAZDID.visitors }],
				rows: d.pages.map((p) => ({ key: p.path, label: pathLabel(p.path), values: { visitors: p.visitors } }))
			}
		}),
		args: (d, _, following) => ({
			following,
			updated: d ? BAZDID.liveAt(jalali(d.at)) : undefined,
			last: d ? lastVisit(d) : undefined,
			emptyText: d ? `${lastVisit(d)} ${BAZDID.liveWhy}` : BAZDID.liveWhy
		})
	}),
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
			},
			entries: d && ends(d.rows, 'entries', BAZDID.entries),
			exits: d && ends(d.rows, 'exits', BAZDID.exits)
		}),
		args: (d, r) => {
			const caption = rangeText(r);
			return { caption, note: moreNote(d?.more), entriesCaption: caption, exitsCaption: caption, entriesEmpty: noPaths(), exitsEmpty: noPaths() };
		}
	}),
	'bazdid.paths': report<Paths>({
		read: (r) => paths(query(r, { limit: 200 })),
		parts: (d) => ({
			// No visit, no totals: a card without a value is not drawn.
			sessions: d?.sessions || undefined,
			avg_session_seconds: d?.sessions ? d.avg_session_seconds : undefined,
			flows: d && {
				shape: 'ranking',
				chart: 'none',
				keyLabel: BAZDID.flow,
				measures: [{ key: 'sessions', label: BAZDID.sessions }],
				rows: d.flows.map((f) => ({ key: f.steps.join('\n'), label: f.steps.map(pathLabel).join(' ← '), values: { sessions: f.sessions } }))
			}
		}),
		args: (_, r) => ({ flowsCaption: rangeText(r), flowsEmpty: noPaths() })
	}),
	'bazdid.places': report<Rows<PlaceRow>>({
		read: (r) => places(query(r, { limit: 200 })),
		parts: (d) => {
			// A row without a city is its province's or country's total: the cities are in it already.
			const totals = d?.rows.filter((p) => p.city === null);
			return {
				countries: totals?.map((p) => ({ key: p.country, value: p.views })),
				provinces: totals?.filter((p) => p.province).map((p) => ({ key: p.province, value: p.views })),
				rows: d && {
					shape: 'ranking',
					chart: 'none',
					keyLabel: BAZDID.place,
					dimensions: [
						{ key: 'province', label: BAZDID.province },
						{ key: 'country', label: BAZDID.country }
					],
					measures: [
						{ key: 'views', label: BAZDID.views },
						{ key: 'visitors', label: BAZDID.visitors }
					],
					rows: d.rows.map((p) => ({
						key: `${p.country}|${p.province}|${p.city ?? ''}`,
						label: placeLabel(p),
						values: { views: p.views, visitors: p.visitors },
						text: { province: p.province ? provinceName(p.province) : '', country: countryName(p.country) }
					}))
				}
			};
		},
		// The map leaves out the same rows as the list, so it says so too.
		args: (d, r) => ({ mapNote: moreNote(d?.more), placesCaption: rangeText(r), placesNote: moreNote(d?.more) })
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
