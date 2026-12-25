import { request } from './core';

/** One customer site as its host reports it (crates/fleet-proto `SiteStatus`). */
export interface SiteStatus {
	site: string;
	domain: string;
	unit: string;
	version: string | null;
	ready: boolean;
	newest_backup_at: string | null;
	/** Absent from a host without the site-care jobs. */
	care?: SiteCare;
	/** What the site uses; absent from a host that does not report it. */
	usage?: SiteUsage;
}

/** Counts, sizes and times about one site; `null` or absent means not known. */
export interface SiteCare {
	backup_bytes?: number | null;
	oldest_backup_bytes?: number | null;
	oldest_backup_at?: string | null;
	backup_has_files?: boolean | null;
	backup_timer?: boolean | null;
	checked_at?: string | null;
	check_ok?: boolean | null;
	restored_at?: string | null;
	cert_not_after?: string | null;
	errors_24h?: number | null;
}

/** crates/fleet-proto `SiteUsage`: a number the host could not read is absent, never 0. */
export interface SiteUsage {
	memory_bytes?: number;
	memory_peak_bytes?: number;
	memory_high_bytes?: number;
	memory_max_bytes?: number;
	data_bytes?: number;
	files_bytes?: number;
	database_bytes?: number;
}

/** One day of one site (crates/modules/fleet `SiteDay`), days being Tehran days. */
export interface SiteDay {
	day: string;
	memory_bytes: number | null;
	memory_most_bytes: number | null;
	memory_peak_bytes: number | null;
	memory_high_bytes: number | null;
	slowed: number;
	cpu_used_nsec: number;
	restarts: number;
	data_bytes: number | null;
	database_bytes: number | null;
	warnings: ('memory_slowed' | 'memory_peak' | 'cpu' | 'restarts')[];
}

/** What a host's agent reported (crates/fleet-proto `StatusReport`). */
export interface StatusReport {
	/** The wire protocol, e.g. `"v1"`. */
	protocol: string;
	agent_version: string;
	host_id: string;
	generated_at: string;
	/** `null` when the agent could not read it; a real 0 means a full disk. */
	disk_free_bytes: number | null;
	/** Absent from an agent that does not report it. */
	disk_total_bytes?: number;
	sites: SiteStatus[];
	offsite: { sent_at: string; sites: string[] } | null;
}

/**
 * One configured host: the latest poll outcome plus the last healthy report.
 * A host the poller has not reached yet has `received_at: null` and nothing else.
 */
export interface HostRow {
	host_id: string;
	received_at: string | null;
	ok: boolean;
	/** `unreachable`, `auth`, `http <code>`, `decode` or `mismatch` (a parse note may follow). */
	error: string | null;
	report: StatusReport | null;
	last_ok_at: string | null;
	/** Today's line of each site that reports its usage, by site id. */
	today?: Record<string, SiteDay>;
}

export interface FleetStatus {
	stale_after_secs: number;
	hosts: HostRow[];
	/** The domain new sites get (`<site>.<zone>`); `null` until the operator sets it. */
	zone: string | null;
	/** What keeps an accepted request from being built: `zone` (no domain for new sites), `sms` (no SMS provider). */
	provision_blockers?: string[];
}

export const siteUsageDays = (host: string, site: string) =>
	request<{ days: SiteDay[] }>('GET', `/v1/fleet/usage?host=${encodeURIComponent(host)}&site=${encodeURIComponent(site)}`);
export const fleetStatus = () => request<FleetStatus>('GET', '/v1/fleet/status');

/** A site request's data (crates/modules/fleet `SiteRequest`). */
export interface SiteRequest {
	site: string;
	pack: string;
	release?: string | null;
	business_name: string;
	city: string;
	phone: string;
	consent: boolean;
	host_id: string;
	state: string;
	job_step?: string | null;
	/** Why a build has been silent too long; it is still followed. */
	waiting?: string | null;
	/** When it was last sent to its host (RFC 3339). */
	since?: string | null;
	failed_step?: string | null;
	/** The host's own line about that failure. */
	failed_reason?: string | null;
	/** The business's own domain, once the host reported it connected. */
	domain?: string | null;
	wanted_domain?: string | null;
	domain_error?: string | null;
	certificate?: 'waiting' | 'ok' | 'failed' | null;
	link_sent?: boolean;
	/** Absent on a request from before this was asked. */
	purpose?: string | null;
	/** The lead this request was made from. */
	lead_id?: string | null;
	holds_name?: boolean;
}

export interface NewSiteRequest {
	site: string;
	pack: string;
	business_name: string;
	city: string;
	/** The landline the site shows. Not the owner's mobile. */
	public_phone?: string;
	/** The mobile the site shows. Not the owner's mobile. */
	public_mobile?: string;
	address?: string;
	map_link?: string;
	instagram?: string;
	hours?: string;
	tagline?: string;
	/** One of the pack's looks, by id; left out = the pack as written. */
	look?: string;
	/** A sample to show someone, or a real customer's site. */
	purpose?: 'sample' | 'client';
	/** Fill the demo with the pack's made-up sample rows. */
	sample_data?: boolean;
	primary_color?: string;
	accent_color?: string;
	/** The owner's own mobile: the sign-in link goes here and it is never shown on the site. */
	phone: string;
	consent: boolean;
	host_id: string;
	lead_id?: string;
}

export const listSiteRequests = () =>
	request<{ items: { id: string; version: number; data: SiteRequest; updated_at?: string }[]; next: string | null }>(
		'GET',
		'/v1/entities/fleet_site_request?sort=updated_at&desc=true&limit=100'
	);

const command = <T>(name: string, input: unknown) => request<T>('POST', `/v1/commands/${name}`, input);
export const requestSite = (input: NewSiteRequest) => command<{ id: string }>('fleet.site.request', input);
/** `fleet.site.accept`, `.retry`, `.stop_waiting`, `.suspend` or `.resume` on one request. */
export const siteAction = (verb: 'accept' | 'retry' | 'stop_waiting' | 'suspend' | 'resume', id: string) =>
	command<{ id: string; job_id: string }>(`fleet.site.${verb}`, { id });

/** `SiteEffort` in crates/modules/fleet/src/effort.rs; minutes, days as `YYYY-MM-DD`. */
export interface SiteEffort {
	site: string;
	first_day: string;
	live_on: string | null;
	days: number | null;
	making_person: number;
	making_assistant: number;
	care_person: number;
	care_assistant: number;
}
export interface WorkSummary {
	sites: SiteEffort[];
	live: number;
	/** Null while no site is live: there is no average then, not a zero. */
	middle_person_minutes: number | null;
	middle_days: number | null;
}
export const workSummary = () => command<WorkSummary>('fleet.site.work_summary', {});

export interface DomainRecord {
	name: string;
	state: 'ok' | 'missing' | 'elsewhere' | 'foreign_v6' | 'extra' | 'unknown';
	found: string[];
	cdn: string | null;
}
export interface DomainCheck {
	host: string;
	/** The A records' value; null = the host has not been told its address. */
	address: string | null;
	records: DomainRecord[];
	ready: boolean;
}
export const checkDomain = (id: string, host: string) =>
	request<DomainCheck>('GET', `/v1/fleet/domain?id=${encodeURIComponent(id)}&host=${encodeURIComponent(host)}`);
/** `host` null takes the site back to its own `<name>.<zone>`. */
export const setSiteDomain = (id: string, host: string | null) =>
	command<{ id: string; job_id: string }>('fleet.site.set_host', { id, host });
export const checkCertificate = (id: string) => command<{ id: string }>('fleet.site.check_certificate', { id });
