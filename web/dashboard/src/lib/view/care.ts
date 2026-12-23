import type { SiteStatus } from '$lib/api/fleet';

/**
 * Which numbers about a site need a person. Red: someone must act. Yellow: look
 * at it. Note: a fact worth seeing, nothing to do today. A number that is not
 * known makes no line: a host without the site-care jobs is not red for it.
 */
export type CareLevel = 'red' | 'yellow' | 'note';

export type CareCode =
	| 'not_ready'
	| 'no_backup_timer'
	| 'backup_old'
	| 'backup_without_files'
	| 'check_failed'
	| 'check_old'
	| 'disk_low'
	| 'cert_ending'
	| 'domain_ending'
	| 'errors'
	| 'restore_never';

export interface CareLine {
	level: CareLevel;
	code: CareCode;
	/** Hours, days, bytes or a count, as the code says; absent when there is none. */
	value?: number;
}

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

export const CARE_LIMITS = {
	backupHours: 26,
	checkDays: 8,
	diskFreeBytes: 2 * 1024 ** 3,
	/** The least share of the disk left free; only where its size is reported. */
	diskFreeShare: 0.1,
	certDays: 14,
	domainDays: 30
} as const;

/** Whole days from `now` until `when`; below 0 once it has passed. */
const daysUntil = (when: string, now: number) => Math.floor((Date.parse(when) - now) / DAY);

export function careLines(
	site: SiteStatus,
	host: { disk_free_bytes: number | null; disk_total_bytes?: number },
	domainExpiresOn: string | null | undefined,
	now: number
): CareLine[] {
	const out: CareLine[] = [];
	const red = (code: CareCode, value?: number) => out.push({ level: 'red', code, ...(value === undefined ? {} : { value }) });
	const care = site.care;

	if (!site.ready) red('not_ready');
	if (care?.backup_timer === false) red('no_backup_timer');
	if (!site.newest_backup_at) red('backup_old');
	else {
		const hours = Math.floor((now - Date.parse(site.newest_backup_at)) / HOUR);
		if (hours >= CARE_LIMITS.backupHours) red('backup_old', hours);
		if (care?.backup_has_files === false) red('backup_without_files');
	}
	if (care?.check_ok === false) red('check_failed');
	else if (care?.checked_at) {
		const days = Math.floor((now - Date.parse(care.checked_at)) / DAY);
		if (days > CARE_LIMITS.checkDays) red('check_old', days);
	}
	const free = host.disk_free_bytes;
	const total = host.disk_total_bytes;
	if (free !== null && (free < CARE_LIMITS.diskFreeBytes || (!!total && free < total * CARE_LIMITS.diskFreeShare))) {
		red('disk_low', free);
	}
	if (care?.cert_not_after) {
		const days = daysUntil(care.cert_not_after, now);
		if (days < CARE_LIMITS.certDays) red('cert_ending', days);
	}
	if (domainExpiresOn) {
		const days = daysUntil(domainExpiresOn, now);
		if (days < CARE_LIMITS.domainDays) red('domain_ending', days);
	}
	// Yellow until a week of real numbers says what is too many.
	if (care?.errors_24h) out.push({ level: 'yellow', code: 'errors', value: care.errors_24h });
	if (care && !care.restored_at) out.push({ level: 'note', code: 'restore_never' });
	return out;
}

const RANK: Record<CareLevel, number> = { red: 2, yellow: 1, note: 0 };

/** The weightiest of a site's lines, for putting the ones that need a person first. */
export const careRank = (lines: CareLine[]) => Math.max(0, ...lines.map((l) => RANK[l.level]));
