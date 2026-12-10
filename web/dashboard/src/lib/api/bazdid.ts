/**
 * Bazdid, the visitor dashboard: the read API contract (types only, W0).
 * Mirrors `crates/server/src/api/bazdid.rs`; lane C implements the routes,
 * the calls are at the end (lane C2). All `GET`, signed-in, every report but
 * `live` takes `RangeQuery`:
 *
 * - `/v1/bazdid/overview` → `Overview`
 * - `/v1/bazdid/pages` → `Report<PageRow>`
 * - `/v1/bazdid/sources` → `Report<SourceRow>`
 * - `/v1/bazdid/devices` → `Devices`
 * - `/v1/bazdid/places` → `Report<PlaceRow>`
 * - `/v1/bazdid/clicks` → `Report<ClickRow>`
 * - `/v1/bazdid/paths` → `Paths`
 * - `/v1/bazdid/live` → `Live`
 */

import { request } from './core';

/** A local calendar day, `YYYY-MM-DD` (Gregorian; shown in Jalali). */
export type Day = string;

export const BAZDID_PATHS = {
	overview: '/v1/bazdid/overview',
	pages: '/v1/bazdid/pages',
	sources: '/v1/bazdid/sources',
	devices: '/v1/bazdid/devices',
	places: '/v1/bazdid/places',
	clicks: '/v1/bazdid/clicks',
	paths: '/v1/bazdid/paths',
	live: '/v1/bazdid/live'
} as const;

export const MAX_RANGE_DAYS = 366;
export const SESSION_RETENTION_DAYS = 30;
export const LIVE_WINDOW_SECS = 300;

/** Query parameters; `from` and `to` inclusive. */
export interface RangeQuery {
	from: Day;
	to: Day;
	compare?: boolean;
	limit?: number;
}

export interface Range {
	from: Day;
	to: Day;
}

export interface Totals {
	/** Distinct daily visitor keys, summed over days. */
	visitors: number;
	views: number;
	avg_seconds: number;
	/** 0..1 */
	bounce_rate: number;
}

export interface DayPoint {
	day: Day;
	visitors: number;
	views: number;
}

export interface Overview {
	range: Range;
	totals: Totals;
	trend: DayPoint[];
	previous: Totals | null;
}

export interface Report<T> {
	range: Range;
	rows: T[];
	/** Rows beyond `limit` that were not returned. */
	more: number;
}

export interface PageRow {
	path: string;
	views: number;
	visitors: number;
	avg_seconds: number;
	entries: number;
	exits: number;
}

export type SourceKind = 'direct' | 'search' | 'social' | 'referral' | 'internal';

export interface SourceRow {
	host: string;
	kind: SourceKind;
	views: number;
	visitors: number;
}

export interface Count {
	key: string;
	views: number;
	visitors: number;
}

export type DeviceClass = 'phone' | 'tablet' | 'desktop' | 'bot' | 'unknown';

export interface Devices {
	range: Range;
	classes: Count[];
	os: Count[];
	browsers: Count[];
	screens: Count[];
}

export interface PlaceRow {
	/** ISO 3166-2, e.g. `IR-23`; empty when unknown. */
	province: string;
	city: string | null;
	country: string;
	views: number;
	visitors: number;
}

export type ClickKind = 'link' | 'button' | 'tracked';

export interface ClickRow {
	path: string;
	kind: ClickKind;
	target: string;
	clicks: number;
}

export interface Flow {
	steps: string[];
	sessions: number;
}

export interface Paths {
	range: Range;
	sessions: number;
	avg_session_seconds: number;
	flows: Flow[];
}

export interface LivePage {
	path: string;
	visitors: number;
}

export interface Live {
	at: string;
	visitors: number;
	pages: LivePage[];
	/** The latest counted view (any visitor), to the minute; absent when none. */
	last_seen?: string | null;
}

// ---- calls (lane C2) ----


/** `from`, `to`, and `compare`/`limit` when set, as a query string. */
export function rangeParams(q: RangeQuery): string {
	const p = new URLSearchParams({ from: q.from, to: q.to });
	if (q.compare) p.set('compare', 'true');
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	return p.toString();
}

const get = <T>(path: string, q: RangeQuery) => request<T>('GET', `${path}?${rangeParams(q)}`);

export const overview = (q: RangeQuery) => get<Overview>(BAZDID_PATHS.overview, q);
export const pages = (q: RangeQuery) => get<Report<PageRow>>(BAZDID_PATHS.pages, q);
export const sources = (q: RangeQuery) => get<Report<SourceRow>>(BAZDID_PATHS.sources, q);
export const devices = (q: RangeQuery) => get<Devices>(BAZDID_PATHS.devices, q);
export const places = (q: RangeQuery) => get<Report<PlaceRow>>(BAZDID_PATHS.places, q);
export const clicks = (q: RangeQuery) => get<Report<ClickRow>>(BAZDID_PATHS.clicks, q);
export const paths = (q: RangeQuery) => get<Paths>(BAZDID_PATHS.paths, q);
export const live = () => request<Live>('GET', BAZDID_PATHS.live);
