import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), updateEntity: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import type { ModuleInfo } from '$lib/types';
import FollowUps from './FollowUps.svelte';
import Funnel from './Funnel.svelte';
import Pipeline from './+page.svelte';
import { CRM } from './messages';
import { menu } from './menu';
import {
	BUSINESS_COLUMNS,
	businessData,
	byStage,
	classify,
	contactData,
	CSV_COLUMNS,
	domainOf,
	assetStats,
	dueFollowUps,
	foldPhone,
	funnel,
	keysOf,
	readImport,
	summarize,
	tomanToRial,
	STAGES,
	OFFERED,
	LEGACY,
	shownStages,
	stageChoices,
	stageLabel
} from './logic';

const header = CSV_COLUMNS.join(',');
const line = (cells: Partial<Record<(typeof CSV_COLUMNS)[number], string>>) =>
	CSV_COLUMNS.map((c) => {
		const v = cells[c] ?? '';
		return /[",\n]/.test(v) ? `"${v.replace(/"/g, '""')}"` : v;
	}).join(',');

/** A synthetic 20-row file in lead-scout's shape, with planted duplicates. */
function fixture(): string {
	const rows = [];
	for (let i = 1; i <= 16; i++) {
		rows.push(
			line({
				name: `کلینیک نمونه ${i}`,
				category: 'dental clinic',
				city: 'شیراز',
				phone: i <= 3 ? `+98713600000${i}` : '',
				website: i === 4 ? 'https://www.clinic4.example' : '',
				source: 'osm',
				source_ref: `osm:node/${i}`,
				collected_at: '2026-12-10T03:44:52.000Z',
				verification: 'unverified',
				usage_restrictions: 'ODbL: attribution required (© OpenStreetMap contributors)'
			})
		);
	}
	// 17: same OSM id as row 2 → certain
	rows.push(line({ name: 'کلینیک تکراری', city: 'شیراز', source: 'osm', source_ref: 'osm:node/2' }));
	// 18: same landline as row 1, written differently → possible
	rows.push(line({ name: 'مطب دیگر', city: 'شیراز', phone: '071-36000001', source: 'osm', source_ref: 'osm:node/918' }));
	// 19: same domain as row 4 → possible
	rows.push(line({ name: 'سایت دیگر', city: 'شیراز', website: 'clinic4.example/about', source: 'osm', source_ref: 'osm:node/919' }));
	// 20: same name and city as row 5, spaced differently (ZWNJ, «دکتر») → possible; a formula-escaped cell
	rows.push(line({ name: 'کلینیک  دکتر نمونه\u200c5', city: 'شیراز', notes: "'=HYPERLINK(1)", source: 'osm', source_ref: 'osm:node/920' }));
	return `﻿${header}\r\n${rows.join('\r\n')}\r\n`;
}

describe('import CSV contract', () => {
	it('accepts exactly the header, with or without the contact columns', () => {
		expect(readImport(`${header}\n`).ok).toBe(true);
		expect(readImport(`${BUSINESS_COLUMNS.join(',')}\n`).ok).toBe(true);
		const swapped = readImport(`city,name,${CSV_COLUMNS.slice(2).join(',')}\n`);
		expect(swapped).toMatchObject({ ok: false, error: 'header' });
		expect(readImport(`${header},extra\n`)).toMatchObject({ ok: false, error: 'header' });
		expect(readImport('')).toMatchObject({ ok: false, error: 'empty' });
	});

	it('strips one leading formula-escape quote, once', () => {
		const r = readImport(`${header}\n${line({ name: "'=1+1", notes: "''x" })}\n`);
		expect(r.ok && r.rows[0].name).toBe('=1+1');
		expect(r.ok && r.rows[0].notes).toBe("'x");
	});

	it('a 20-row dry run: certain skipped, possible listed, nothing merged', () => {
		const r = readImport(fixture());
		if (!r.ok) throw new Error('fixture rejected');
		expect(r.rows).toHaveLength(20);
		expect(r.rows[19].notes).toBe('=HYPERLINK(1)');
		const v = classify(r.rows, []);
		expect(summarize(v)).toEqual({ total: 20, new: 16, certain: 1, possible: 3, invalid: 0 });
		expect(v[16]).toMatchObject({ kind: 'certain' });
		expect(v[17]).toMatchObject({ kind: 'possible', matches: [{ reasons: ['phone'] }] });
		expect(v[18]).toMatchObject({ kind: 'possible', matches: [{ reasons: ['domain'] }] });
		expect(v[19]).toMatchObject({ kind: 'possible', matches: [{ reasons: ['name_city'] }] });
		// a second import of the same file: every row is a certain duplicate
		const again = classify(r.rows, r.rows.map((x) => keysOf(x)));
		expect(summarize(again).certain).toBe(20);
	});

	it('maps rows onto entity data', () => {
		const r = readImport(`${header}\n${line({ name: 'الف', source: 'weird', verification: 'x', collected_at: 'nope', contact_name: 'ب', contact_phone: '09121234567' })}\n`);
		if (!r.ok) throw new Error();
		expect(businessData(r.rows[0])).toMatchObject({ name: 'الف', source: 'import', verification: 'unverified', collected_at: null });
		expect(contactData(r.rows[0])).toMatchObject({ name: 'ب', phone: '09121234567', email: null });
		expect(contactData({ ...r.rows[0], contact_name: '' })).toBeNull();
	});

	it('folds phones and domains', () => {
		expect(foldPhone('+98 71 3628 2628')).toBe(foldPhone('۰۷۱-۳۶۲۸۲۶۲۸'));
		expect(domainOf('https://instagram.com/clinic')).toBe('');
		expect(domainOf('www.Clinic.ir/x')).toBe('clinic.ir');
	});
});

describe('pipeline and follow-ups', () => {
	const now = new Date('2026-12-10T08:00:00.000Z'); // 11:30 in Tehran
	const opp = (id: string, stage: string, at?: string) => ({ id, version: 1, data: { title: id, stage, next_follow_up: at ?? null } });

	it('today or overdue, open only, oldest first', () => {
		const due = dueFollowUps(
			[
				opp('late', 'contacted', '2026-12-08T05:30:00.000Z'),
				opp('today', 'demo', '2026-12-10T19:00:00.000Z'), // still the 10th in Tehran (22:30)
				opp('tomorrow', 'demo', '2026-12-10T21:00:00.000Z'), // 00:30 on the 11th in Tehran
				opp('lost', 'lost', '2026-12-01T05:30:00.000Z'),
				opp('none', 'meeting')
			],
			now,
			'Asia/Tehran'
		);
		expect(due.map((o) => o.id)).toEqual(['late', 'today']);
	});

	it('groups by stage in order', () => {
		const g = byStage([opp('a', 'demo'), opp('b', 'proposal'), opp('c', '??')]);
		expect(Object.keys(g)).toEqual([...STAGES]);
		expect(OFFERED).toHaveLength(14);
		expect(STAGES.filter((x) => !OFFERED.includes(x))).toEqual(LEGACY);
		expect(shownStages((x) => g[x].length)).toEqual([...OFFERED.slice(0, 7), 'demo', ...OFFERED.slice(7)]);
		expect(stageChoices({}, 'won', 'قدیمی').map((o) => o.value)).toContain('won');
		expect(stageChoices({}, 'meeting', 'قدیمی').map((o) => o.value)).not.toContain('won');
		expect(stageLabel({ demo: 'نمایش محصول' }, 'demo', 'قدیمی')).toBe('نمایش محصول (قدیمی)');
		expect(g.demo.map((o) => o.id)).toEqual(['a']);
		expect(g.discovered.map((o) => o.id)).toEqual(['c']);
	});

	it('the pipeline is in the menu only with the CRM on', () => {
	const ctx = (types: string[]) => ({
		groups: [],
		perms: [],
		entities: types.map((type) => ({ kind: 'record' as const, type, version: 1, label: '', hint: '', description: '', label_plural: '', title_field: '', schema: {} }))
	});
		expect(typeof menu === 'function' && menu(ctx(['crm_opportunity']))).toMatchObject([{ href: '/crm', section: 'audience' }]);
		expect(typeof menu === 'function' && menu(ctx(['lead']))).toEqual([]);
	});

	it('«پیگیری‌های امروز» lists what is due, linked to its record', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(now);
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [
				{ id: 'o1', version: 1, data: { title: 'سایت کلینیک', business: 'b1', stage: 'demo', next_follow_up: '2026-12-09T06:00:00.000Z' } },
				{ id: 'o2', version: 1, data: { title: 'بعداً', business: 'b1', stage: 'demo', next_follow_up: '2026-12-20T06:00:00.000Z' } }
			],
			next: null,
			ref_titles: { b1: 'کلینیک الف' }
		});
		render(FollowUps);
		await waitFor(() => expect(screen.getByTestId('followups')).toBeInTheDocument());
		const link = screen.getByRole('link', { name: 'سایت کلینیک' });
		expect(link.getAttribute('href')).toContain('/e/crm_opportunity/o1');
		expect(screen.queryByText('بعداً')).toBeNull();
		expect(screen.getByText('کلینیک الف')).toBeInTheDocument();
		vi.useRealTimers();
	});

	const withDrafts = (drafts: unknown[]) => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(now);
		vi.mocked(mods.modules).mockResolvedValue([
			{
				id: 'crm',
				enabled: true,
				entities: [
					{ type: 'crm_opportunity', schema: { properties: {} } },
					{ type: 'crm_outreach_draft', schema: { properties: {} } }
				]
			} as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) => ({
			items:
				t === 'crm_outreach_draft'
					? drafts
					: [{ id: 'o1', version: 1, data: { title: 'سایت کلینیک', stage: 'demo', stale: true, next_follow_up: '2026-12-09T06:00:00.000Z' } }],
			next: null,
			ref_titles: {}
		})) as never);
	};

	it('the follow-ups card marks a stale opportunity', async () => {
		withDrafts([]);
		render(FollowUps);
		await screen.findByTestId('followups');
		expect(screen.getByText(CRM.staleBadge)).toBeInTheDocument();
		expect(screen.queryByText(CRM.hasOpenDraft)).toBeNull();
		vi.useRealTimers();
	});

	it('a due opportunity with an open draft links to the queue', async () => {
		withDrafts([{ id: 'd1', version: 1, data: { opportunity: 'o1', state: 'draft' } }]);
		render(FollowUps);
		const link = await screen.findByRole('link', { name: CRM.hasOpenDraft });
		expect(link.getAttribute('href')).toContain('/crm/queue');
		vi.useRealTimers();
	});

	it('one list holds due tasks and follow-ups, and a task is marked done', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(now);
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] },
			{ id: 'work', enabled: true, entities: [] }
		] as unknown as ModuleInfo[]);
		const task = (id: string, title: string, due: string, extra = {}) => ({
			id,
			version: 3,
			data: { title, due, state: 'open', ...extra }
		});
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) => ({
			items:
				t === 'work_task'
					? [
							task('t1', 'تأیید ۲ نوبت فردا', '2026-12-09', { about: 'bookings', about_id: '2026-12-10' }),
							task('t2', 'بعداً', '2026-12-30')
						]
					: [{ id: 'o1', version: 1, data: { title: 'سایت کلینیک', stage: 'demo', next_follow_up: '2026-12-09T06:00:00.000Z' } }],
			next: null,
			ref_titles: {}
		})) as never);
		const update = vi.mocked(entities.updateEntity).mockResolvedValue({ version: 4 });
		render(FollowUps);
		const link = await screen.findByRole('link', { name: 'تأیید ۲ نوبت فردا' });
		expect(link.getAttribute('href')).toContain('/appointments?date=2026-12-10');
		expect(await screen.findByRole('link', { name: 'سایت کلینیک' })).toBeInTheDocument();
		expect(screen.queryByText('بعداً')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: /انجام شد/ }));
		expect(update).toHaveBeenCalledWith('work_task', 't1', expect.objectContaining({ state: 'done' }), 3);
		await waitFor(() => expect(screen.queryByText('تأیید ۲ نوبت فردا')).toBeNull());
		vi.useRealTimers();
	});

	it('shows nothing when the CRM is off', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		const { container } = render(FollowUps);
		await new Promise((r) => setTimeout(r, 0));
		expect(container.querySelector('[data-testid="followups"]')).toBeNull();
	});
});

describe('funnel', () => {
	const row = (id: string, data: Record<string, unknown>) => ({ id, data });
	const act = (id: string, kind: string, opportunity: string, asset_tag = '') =>
		row(id, { kind, opportunity, asset_tag });

	it('counts_found_and_scored', () => {
		const f = funnel(
			[row('b1', { score: 80 }), row('b2', { score: 0 }), row('b3', { score: 'x' }), row('b4', { score: null })],
			[],
			[]
		);
		expect(f.found).toBe(4);
		expect(f.scored).toBe(2);
	});

	it('unknown_stage_counts_as_discovered', () => {
		const f = funnel([], [row('o1', { stage: 'demo' }), row('o2', { stage: 'bogus' }), row('o3', {})], []);
		expect(f.stages.demo).toBe(1);
		expect(f.stages.discovered).toBe(2);
	});

	it('counts_distinct_opportunities_per_kind', () => {
		const f = funnel(
			[],
			[row('o1', { stage: 'won' }), row('o2', {})],
			[act('a1', 'outreach_sent', 'o1'), act('a2', 'outreach_sent', 'o1'), act('a3', 'outreach_sent', 'o2'), act('a4', 'reply', 'o1'), act('a5', 'link_opened', 'o2')]
		);
		expect(f.outreach).toBe(2);
		expect(f.replies).toBe(1);
		expect(f.linksOpened).toBe(1);
		expect(f.won).toBe(1);
	});

	it('distinct_opportunities_ignore_empty_ids', () => {
		const f = funnel([], [], [act('a1', 'outreach_sent', ''), act('a2', 'outreach_sent', ''), act('a3', 'outreach_sent', 'o1')]);
		expect(f.outreach).toBe(1);
	});

	it('asset_stats_group_by_tag_and_sort', () => {
		const stats = assetStats(
			[
				act('1', 'outreach_sent', 'o1', 'b'),
				act('2', 'outreach_sent', 'o2', 'b'),
				act('3', 'outreach_sent', 'o3', 'a'),
				act('4', 'reply', 'o3', 'a'),
				act('5', 'outreach_sent', 'o4', 'ghost'),
				act('6', 'outreach_sent', 'o5', '')
			],
			[row('s1', { tag: 'a', title: 'Alpha' }), row('s2', { tag: 'b', title: 'Beta' })]
		);
		expect(stats.map((s) => s.tag)).toEqual(['a', 'b', 'ghost']);
		expect(stats[0]).toEqual({ tag: 'a', title: 'Alpha', sent: 1, replies: 1, opened: 0 });
		expect(stats[2].title).toBe('ghost');
	});
});

describe('Funnel card', () => {
	const crmOn = () =>
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
	const page = (items: { id: string; data: Record<string, unknown> }[], next: string | null = null) => ({
		items: items.map((i) => ({ ...i, version: 1 })),
		next,
		ref_titles: {}
	});

	it('shows_counts_and_assets', async () => {
		crmOn();
		const byType: Record<string, ReturnType<typeof page>> = {
			crm_business: page([
				{ id: 'b1', data: { score: 70 } },
				{ id: 'b2', data: {} }
			]),
			crm_opportunity: page([
				{ id: 'o1', data: { stage: 'demo' } },
				{ id: 'o2', data: { stage: 'won' } }
			]),
			crm_activity: page([
				{ id: 'a1', data: { kind: 'outreach_sent', opportunity: 'o1', asset_tag: 'dental-1' } },
				{ id: 'a2', data: { kind: 'reply', opportunity: 'o1', asset_tag: 'dental-1' } }
			]),
			crm_growth_asset: page([{ id: 's1', data: { tag: 'dental-1', title: 'پیامک دندان‌پزشک' } }])
		};
		vi.mocked(entities.listEntities).mockImplementation(async (t: string) => byType[t] ?? page([]));
		render(Funnel);
		const card = await screen.findByTestId('funnel');
		await waitFor(() => expect(card.textContent).toContain('پیامک دندان‌پزشک'));
		const num = (id: string) => screen.getByTestId(id).querySelector('.num')?.textContent;
		const asset = screen.getByTestId('funnel-asset-dental-1').textContent ?? '';
		expect(asset).toContain('ارسال ۱');
		expect(asset).toContain('پاسخ ۱');
		expect(asset).toContain('باز شد ۰');
		expect(num('funnel-found')).toBe('۲');
		expect(num('funnel-scored')).toBe('۱');
		expect(num('funnel-stage-demo')).toBe('۱');
		expect(num('funnel-stage-won')).toBe('۱');
		expect(screen.queryByTestId('funnel-won')).toBeNull();
	});

	it('counts_every_page', async () => {
		crmOn();
		const rows = (n: number, from = 0) => Array.from({ length: n }, (_, i) => ({ id: `b${from + i}`, data: {} }));
		vi.mocked(entities.listEntities).mockImplementation(async (t: string, o?: { after?: string }) => {
			if (t !== 'crm_business') return page([]);
			return o?.after ? page(rows(5, 200)) : page(rows(200), 'p2');
		});
		render(Funnel);
		await waitFor(() => expect(screen.getByTestId('funnel-found').textContent).toContain('۲۰۵'));
	});

	it('empty_crm_says_so', async () => {
		crmOn();
		vi.mocked(entities.listEntities).mockImplementation(async () => page([]));
		render(Funnel);
		const card = await screen.findByTestId('funnel');
		await waitFor(() => expect(card.textContent).toContain('هنوز داده‌ای نیست'));
		expect(screen.getByTestId('funnel-found').textContent).toContain('۰');
	});

	it('shows_nothing_when_crm_is_off', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		const { container } = render(Funnel);
		await new Promise((r) => setTimeout(r, 0));
		expect(container.querySelector('[data-testid="funnel"]')).toBeNull();
	});
});

describe('demo from an opportunity (#415)', () => {
	const page = (items: unknown[]) => ({ items, next: null, ref_titles: { b1: 'کلینیک الف' } });
	function setup(opps: Record<string, unknown>[]) {
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) =>
			t === 'crm_business'
				? page([{ id: 'b1', version: 1, data: { name: 'کلینیک الف', city: 'شیراز' } }])
				: page(opps.map((data, i) => ({ id: `o${i + 1}`, version: 1, data })))) as never);
	}

	it('shows «ساخت دمو» with the business prefilled, and no tracking link without a demo', async () => {
		setup([{ title: 'سایت', business: 'b1', stage: 'demo', demo_url: '', demo_tag: '' }]);
		render(Pipeline);
		const card = await screen.findByTestId('opportunity');
		expect(card.querySelector('[data-testid="tracking-link"]')).toBeNull();
		expect(screen.getByRole('button', { name: 'ساخت دمو' })).toBeInTheDocument();
	});

	it('shows the tracking link and a copy button when a demo is attached', async () => {
		setup([{ title: 'سایت', business: 'b1', stage: 'demo', demo_url: 'https://x.karbaft.ir', demo_tag: 'a1b2c3d4e5f6' }]);
		render(Pipeline);
		const row = await screen.findByTestId('tracking-link');
		expect(row.textContent).toContain(`${window.location.origin}/d/a1b2c3d4e5f6`);
		expect(screen.getByRole('button', { name: 'رونوشت پیوند' })).toBeInTheDocument();
	});

	it('shows no link row when only one of demo_url and demo_tag is set', async () => {
		setup([
			{ title: 'الف', business: 'b1', stage: 'demo', demo_url: 'https://x.karbaft.ir', demo_tag: '' },
			{ title: 'ب', business: 'b1', stage: 'demo', demo_url: '', demo_tag: 'a1b2c3d4e5f6' }
		]);
		render(Pipeline);
		await screen.findAllByTestId('opportunity');
		expect(screen.queryByTestId('tracking-link')).toBeNull();
	});

	it('links «ساخت دمو» with the opportunity, business, city and pack, and hides it once a demo exists', async () => {
		setup([
			{ title: 'سایت', business: 'b1', stage: 'demo', demo_url: '', demo_tag: '' },
			{ title: 'دارد', business: 'b1', stage: 'demo', demo_url: 'https://x.karbaft.ir', demo_tag: 'a1b2c3d4e5f6' }
		]);
		const goto = vi.mocked((await import('$app/navigation')).goto);
		render(Pipeline);
		const buttons = await screen.findAllByRole('button', { name: 'ساخت دمو' });
		expect(buttons).toHaveLength(1);
		await fireEvent.click(buttons[0]);
		const url = new URL(String(goto.mock.calls.at(-1)?.[0]), 'http://x');
		expect(url.pathname.endsWith('/fleet/requests')).toBe(true);
		expect(Object.fromEntries(url.searchParams)).toEqual({ opp: 'o1', business: 'کلینیک الف', city: 'شیراز', pack: 'dental' });
		expect(screen.getByTestId('tracking-link').textContent).toContain(CRM.linkCaveat);
	});
});

describe("a deal's value on the board", () => {
	/** The board of one deal worth 250,000 minor units, with the site's currency as it is known by then. */
	async function board(currency: string) {
		session.currency = currency;
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) => ({
			items: t === 'crm_opportunity' ? [{ id: 'o1', version: 1, data: { title: 'سایت', stage: 'demo', estimated_value_rial: 250_000 } }] : [],
			next: null,
			ref_titles: {}
		})) as never);
		render(Pipeline);
		return await screen.findByTestId('opportunity');
	}
	afterEach(() => (session.currency = ''));

	it('is toman on a rial site, as ever', async () => {
		expect((await board('IRR')).textContent).toContain('۲۵٬۰۰۰ تومان');
	});

	it('is euro on a euro site', async () => {
		const text = (await board('EUR')).textContent;
		expect(text).toContain(showAmount(250_000, 'EUR'));
		expect(text).not.toMatch(/تومان|ریال/);
	});

	// 2,500.00 euro read «۲۵٬۰۰۰ تومان» until the currency had come, and for good where its answer failed.
	it.each([
		['EUR', '€'],
		['IRR', '۲۵٬۰۰۰ تومان']
	])('is unknown until the currency has come (%s), never a number and never a guess', async (currency, says) => {
		const card = await board('');
		expect(card.textContent).toContain(MONEY.unknown);
		expect(card.textContent).not.toMatch(/تومان|ریال|[0-9۰-۹]/);
		session.currency = currency;
		await waitFor(() => expect(card.textContent).toContain(says));
		expect(card.textContent).not.toContain(MONEY.unknown);
	});
});

describe('tomanToRial (#415)', () => {
	it.each([
		['', undefined],
		['   ', undefined],
		['0', 0],
		['1500', 15000],
		['۲٬۵۰۰٬۰۰۰', 25000000],
		['2.5', null],
		['-5', null],
		['abc', null],
		['999999999999999999', null],
		['900000000000001', null]
	])('%j -> %j', (text, want) => {
		expect(tomanToRial(text)).toBe(want);
	});

	it('accepts the largest amount under the cap', () => {
		expect(tomanToRial('900000000000000')).toBe(9e15);
	});
});
