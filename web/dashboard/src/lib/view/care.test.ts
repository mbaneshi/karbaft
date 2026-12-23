import { describe, expect, it } from 'vitest';
import type { SiteCare, SiteStatus } from '$lib/api/fleet';
import { careLines, careRank } from './care';

const NOW = Date.parse('2026-12-23T12:00:00Z');
const GB = 1024 ** 3;

const healthy: SiteCare = {
	backup_timer: true,
	backup_has_files: true,
	check_ok: true,
	checked_at: '2026-12-18T05:40:00Z',
	restored_at: '2026-12-01T10:00:00Z',
	cert_not_after: '2027-02-01T00:00:00Z',
	errors_24h: 0
};

const site = (care?: SiteCare, over: Partial<SiteStatus> = {}): SiteStatus => ({
	site: 'lab',
	domain: 'lab.example.ir',
	unit: 'active',
	version: '0.1.0',
	ready: true,
	newest_backup_at: '2026-12-23T00:00:00Z',
	care,
	...over
});

const lines = (s: SiteStatus, disk: number | null = 50 * GB, domain: string | null = null) =>
	careLines(s, { disk_free_bytes: disk }, domain, NOW).map((l) => `${l.level}:${l.code}`);

describe('careLines', () => {
	it('says nothing about a healthy site', () => {
		expect(lines(site(healthy))).toEqual([]);
	});

	it('is red for a site without its backup timer', () => {
		expect(lines(site({ ...healthy, backup_timer: false }))).toEqual(['red:no_backup_timer']);
	});

	it('is red for a backup of 26 hours, none at all, or one without files', () => {
		expect(lines(site(healthy, { newest_backup_at: '2026-12-22T11:00:00Z' }))).toEqual([]);
		expect(lines(site(healthy, { newest_backup_at: '2026-12-22T10:00:00Z' }))).toEqual(['red:backup_old']);
		expect(lines(site(healthy, { newest_backup_at: null }))).toEqual(['red:backup_old']);
		expect(lines(site({ ...healthy, backup_has_files: false }))).toEqual(['red:backup_without_files']);
	});

	it('is red for a damaged copy, and for a check older than eight days', () => {
		expect(lines(site({ ...healthy, check_ok: false }))).toEqual(['red:check_failed']);
		expect(lines(site({ ...healthy, checked_at: '2026-12-11T05:00:00Z' }))).toEqual(['red:check_old']);
	});

	it('is red for a full disk, an ending certificate and an ending domain', () => {
		expect(lines(site(healthy), GB)).toEqual(['red:disk_low']);
		expect(lines(site({ ...healthy, cert_not_after: '2027-01-01T00:00:00Z' }))).toEqual(['red:cert_ending']);
		expect(lines(site(healthy), 50 * GB, '2027-01-10')).toEqual(['red:domain_ending']);
		expect(lines(site(healthy), 50 * GB, '2027-03-01')).toEqual([]);
	});

	it('is yellow, with the raw number, for errors, and notes a restore never proven', () => {
		const got = careLines(site({ ...healthy, errors_24h: 7, restored_at: null }), { disk_free_bytes: null }, null, NOW);
		expect(got).toEqual([
			{ level: 'yellow', code: 'errors', value: 7 },
			{ level: 'note', code: 'restore_never' }
		]);
	});

	it('is red under a tenth of the disk, only when its size is known', () => {
		const on = (free: number, total?: number) =>
			careLines(site(healthy), { disk_free_bytes: free, disk_total_bytes: total }, null, NOW).map((l) => l.code);
		expect(on(9 * GB, 100 * GB)).toEqual(['disk_low']);
		expect(on(11 * GB, 100 * GB)).toEqual([]);
		expect(on(9 * GB)).toEqual([]);
	});

	it('ranks a red site above a yellow one, and that above the rest', () => {
		const rank = (s: SiteStatus) => careRank(careLines(s, { disk_free_bytes: null }, null, NOW));
		expect(rank(site({ ...healthy, backup_timer: false }))).toBeGreaterThan(rank(site({ ...healthy, errors_24h: 1 })));
		expect(rank(site({ ...healthy, errors_24h: 1 }))).toBeGreaterThan(rank(site({ ...healthy, restored_at: null })));
		expect(rank(site(healthy))).toBe(0);
	});

	it('does not turn unknown numbers into lines', () => {
		expect(lines(site(undefined), null)).toEqual([]);
		expect(lines(site({}), null)).toEqual(['note:restore_never']);
	});
});
