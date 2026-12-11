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
	protocol: number;
	agent_version: string;
	host_id: string;
	generated_at: string;
	/** 0 also means "the disk check failed" (a known engine limitation). */
	disk_free_bytes: number;
	sites: SiteStatus[];
	offsite: { sent_at: string; sites: string[] } | null;
}

/** One polled host: the latest poll outcome plus the last healthy report. */
export interface HostRow {
	host_id: string;
	received_at: string;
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
