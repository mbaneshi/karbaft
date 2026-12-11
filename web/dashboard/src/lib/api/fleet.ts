import { request } from './core';

/** One customer site as its host reports it (crates/fleet-proto `SiteStatus`). */
export interface SiteStatus {
	site: string;
	domain: string;
	unit: string;
	version: string | null;
	ready: boolean;
	newest_backup_at: string | null;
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
}

export interface FleetStatus {
	stale_after_secs: number;
	hosts: HostRow[];
}

export const fleetStatus = () => request<FleetStatus>('GET', '/v1/fleet/status');
