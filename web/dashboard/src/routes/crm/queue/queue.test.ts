import { KIT } from '$lib/messages/kit';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { session } from '$lib/session.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/crm', () => ({
	checkOutreach: vi.fn(),
	closedBusinesses: vi.fn(),
	approveOutreach: vi.fn(),
	rejectOutreach: vi.fn(),
	markSentOutreach: vi.fn(),
	reconcileOutreach: vi.fn(),
	setOutreachSettings: vi.fn(),
	logReply: vi.fn(),
	draftOutreach: vi.fn(),
	recordPayment: vi.fn()
}));

import { Problem } from '$lib/api';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import * as auth from '$lib/api/auth';
import * as crm from '$lib/api/crm';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import type { ModuleInfo } from '$lib/types';
import { CRM } from '../messages';
import { MONEY } from '$lib/messages/money';
import { menu } from '../menu';
import Pipeline from '../+page.svelte';
import { isReferral, isFollowUp, settingsError, channelLabel, newestFirst, refusalMessage, settingsPatch, DEFAULT_SETTINGS, stateLabel, visibleInQueue } from './logic';
import Queue from './+page.svelte';

const CODES = [
	'do_not_contact',
	'cold_sms_disabled',
	'needs_mobile',
	'needs_bale_id',
	'demo_missing',
	'link_base_missing',
	'wrong_state',
	'stale_draft',
	'cap_daily',
	'quiet_hours',
	'recontact',
	'contact_mismatch',
	'asset_missing',
	'body_too_long',
	'placeholder_unfilled',
	'limits_unavailable'
];
const STATES = ['draft', 'queued', 'sent', 'failed', 'approved', 'sent_manual', 'rejected'];

// These screens count in rial; the shell sets the currency once `/v1/site/info` has answered.
beforeEach(() => {
	session.currency = 'IRR';
});

describe('queue copy', () => {
	it.each(CODES)('has Persian copy for %s', (code) => {
		const m = refusalMessage(code);
		expect(m).toMatch(/[؀-ۿ]/);
		expect(m).not.toContain(code);
		expect(m).not.toContain(CRM.refusalUnknown('x').slice(0, 12));
	});
	it('says the exact cap_daily words', () => {
		expect(refusalMessage('cap_daily')).toBe('سقف ارسال امروز پر شده است؛ فردا دوباره امتحان کنید.');
	});
	it('falls back honestly on an unknown code', () => {
		expect(refusalMessage('brand_new')).toBe(CRM.refusalUnknown('brand_new'));
		expect(refusalMessage('brand_new')).toContain('brand_new');
	});
	it.each(STATES)('labels state %s', (s) => {
		expect(stateLabel(s)).toMatch(/[؀-ۿ]/);
	});
	it('keeps an unknown state or channel as is', () => {
		expect(stateLabel('zzz')).toBe('zzz');
		expect(channelLabel('zzz')).toBe('zzz');
	});
	it('labels the three channels', () => {
		expect(['manual', 'bale', 'sms'].map(channelLabel)).toEqual(['دستی', 'بله', 'پیامک']);
	});
	it('shows only draft, approved, queued and failed', () => {
		expect(STATES.filter(visibleInQueue)).toEqual(['draft', 'queued', 'failed', 'approved']);
	});
	it('sorts newest first and builds a minimal settings patch', () => {
		expect(newestFirst([{ id: 'a', updated_at: '2026-01-01' }, { id: 'b', updated_at: '2026-02-01' }]).map((r) => r.id)).toEqual(['b', 'a']);
		expect(settingsPatch(DEFAULT_SETTINGS, { ...DEFAULT_SETTINGS, daily_cap: 5 })).toEqual({ daily_cap: 5 });
		expect(settingsPatch(DEFAULT_SETTINGS, DEFAULT_SETTINGS)).toEqual({});
	});
	it('puts the queue in the menu right after the pipeline, only with the draft entity', () => {
	const ctx = (types: string[]) => ({
		groups: [],
		perms: [],
		entities: types.map((type) => ({ kind: 'record' as const, type, version: 1, label: '', hint: '', description: '', label_plural: '', title_field: '', schema: {} }))
	});
		const items = typeof menu === 'function' ? menu(ctx(['crm_opportunity', 'crm_outreach_draft'])) : [];
		expect(items.map((i) => [i.label, i.order])).toEqual([[CRM.pipeline, 21], [CRM.queue, 22]]);
		expect(typeof menu === 'function' && menu(ctx(['crm_opportunity'])).map((i) => i.label)).toEqual([CRM.pipeline]);
	});
});

type D = Record<string, unknown>;
const page = (items: unknown[], ref_titles: Record<string, string> = {}) => ({ items, next: null, ref_titles });
const row = (id: string, data: D, updated_at = '2026-12-17T10:00:00.000Z') => ({ id, version: 3, data, updated_at });
const draft = (id: string, extra: D = {}, at?: string) =>
	row(id, { opportunity: 'o1', asset_tag: 'intro-1', channel: 'manual', body: `متن ${id}`, state: 'draft', ...extra }, at);
const ok = (extra: Partial<crm.OutreachCheck> = {}): crm.OutreachCheck => ({ ok: true, recipient_masked: null, channel: 'manual', version: 3, body: 'متن m', ...extra });
const checkBy = (over: Record<string, Partial<crm.OutreachCheck>> = {}) => (async (id: string) => ok({ body: `متن ${id}`, ...(over[id] ?? {}) })) as never;

function setup(drafts: unknown[], settings: unknown[] = []) {
	vi.mocked(mods.modules).mockResolvedValue([
		{ id: 'crm', enabled: true, entities: [{ type: 'crm_outreach_draft', schema: { properties: {} } }] } as unknown as ModuleInfo
	]);
	vi.mocked(entities.listEntities).mockImplementation((async (t: string) =>
		t === 'crm_outreach_draft' ? page(drafts, { o1: 'سایت دندانپزشکی' }) : t === 'crm_outreach_settings' ? page(settings) : page([])) as never);
}

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(crm.reconcileOutreach).mockResolvedValue({ sent: 0, failed: 0 });
	vi.mocked(crm.closedBusinesses).mockResolvedValue([]);
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'o', perms: ['*:*'] } as auth.Me);
});

describe('the approval queue page', () => {
	it('reconciles once on open and lists drafts newest first, never a raw number', async () => {
		setup([draft('d1', {}, '2026-12-16T10:00:00.000Z'), draft('d2', { channel: 'sms' }, '2026-12-17T10:00:00.000Z'), draft('d3', { state: 'sent_manual' })]);
		vi.mocked(crm.checkOutreach).mockImplementation(
			checkBy({ d2: { channel: 'sms', recipient_masked: '***4567', body: 'متن d2\nلغو ۱۱' } })
		);
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		expect(rows).toHaveLength(2);
		expect(rows[0].textContent).toContain('متن d2');
		expect(rows[0].textContent).toContain('***4567');
		expect(rows[0].textContent).toContain('لغو ۱۱');
		expect(rows[0].textContent).toContain('intro-1');
		expect(rows[0].textContent).toContain('پیامک');
		expect(rows[0].textContent).toContain(CRM.states.draft);
		expect(rows[0].textContent).toContain('سایت دندانپزشکی');
		expect(rows[0].textContent).not.toMatch(/09\d{9}/);
		expect(crm.reconcileOutreach).toHaveBeenCalledTimes(1);
	});

	it('offers «تأیید و ارسال» for bale and sms and «تأیید» for manual, only when check is ok', async () => {
		setup([draft('s', { channel: 'sms' }), draft('m')]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy());
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		const by = (t: string) => rows.find((r) => r.textContent?.includes(t))!;
		expect(within(by('متن s')).getByRole('button', { name: /^تأیید و ارسال:/ })).toBeInTheDocument();
		expect(within(by('متن m')).getByRole('button', { name: /^تأیید:/ })).toBeInTheDocument();
		expect(within(by('متن m')).queryByRole('button', { name: /^تأیید و ارسال:/ })).toBeNull();
	});

	it('a message about their site links to it and asks to open it first', async () => {
		setup([draft('p'), draft('m')]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy({ p: { site: 'https://clinic.test' } }));
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		const by = (t: string) => rows.find((r) => r.textContent?.includes(t))!;
		const link = within(by('متن p')).getByRole('link', { name: CRM.openSite });
		expect(link).toHaveAttribute('href', 'https://clinic.test');
		expect(link).toHaveAttribute('target', '_blank');
		expect(link).toHaveAttribute('rel', 'noopener noreferrer');
		expect(by('متن p').textContent).toContain('پیش از تأیید، سایت را یک بار باز کنید');
		expect(within(by('متن m')).queryByRole('link', { name: CRM.openSite })).toBeNull();
	});

	it('a draft whose check fails has no approve button and shows the Persian reason', async () => {
		setup([draft('x', { channel: 'sms' })]);
		vi.mocked(crm.checkOutreach).mockResolvedValue({ ok: false, code: 'cold_sms_disabled', recipient_masked: '***4567', channel: 'sms', version: 3, body: 'متن m' });
		render(Queue);
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain(refusalMessage('cold_sms_disabled')));
		expect(within(r).queryByRole('button', { name: /^تأیید:/ })).toBeNull();
		expect(within(r).queryByRole('button', { name: /^تأیید و ارسال:/ })).toBeNull();
		expect(within(r).getByRole('button', { name: /^رد:/ })).toBeInTheDocument();
		expect(crm.approveOutreach).not.toHaveBeenCalled();
	});

	it('a draft approved before the business said no shows why, with no text and no button', async () => {
		setup([draft('a', { state: 'approved' }), draft('b', { state: 'approved', opportunity: 'o2' })]);
		const drafts = vi.mocked(entities.listEntities).getMockImplementation()!;
		vi.mocked(entities.listEntities).mockImplementation((async (t: string, q: never) =>
			t === 'crm_opportunity' ? page([row('o1', { business: 'b1' }), row('o2', { business: 'b2' })]) : drafts(t, q)) as never);
		vi.mocked(crm.closedBusinesses).mockResolvedValue(['b1']);
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		const closed = rows.find((r) => r.textContent?.includes(refusalMessage('do_not_contact')))!;
		expect(closed.textContent).not.toContain('متن a');
		expect(within(closed).queryByRole('button')).toBeNull();
		const open = rows.find((r) => r.textContent?.includes('متن b'))!;
		expect(within(open).getByRole('button')).toBeInTheDocument();
	});

	it('shows no approved text when the list of the closed cannot be read', async () => {
		setup([draft('a', { state: 'approved' })]);
		vi.mocked(crm.closedBusinesses).mockRejectedValue(new Error('boom'));
		render(Queue);
		await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
		expect(screen.queryByText('متن a')).toBeNull();
	});

	it('a failed check call shows no approve button either', async () => {
		setup([draft('x')]);
		vi.mocked(crm.checkOutreach).mockRejectedValue(new Error('boom'));
		render(Queue);
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(within(r).queryByText(CRM.rowChecking)).toBeNull());
		expect(within(r).queryByRole('button', { name: /^تأیید:/ })).toBeNull();
	});

	it('approve passes the version from check, once, and a queued sms leaves the waiting list', async () => {
		setup([draft('s', { channel: 'sms' })]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok({ channel: 'sms', recipient_masked: '***4567', body: 'متن s', version: 7 }));
		vi.mocked(crm.approveOutreach).mockResolvedValue({ state: 'queued' });
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^تأیید و ارسال:/ }));
		await waitFor(() => expect(crm.approveOutreach).toHaveBeenCalledWith('s', 7));
		expect(crm.approveOutreach).toHaveBeenCalledTimes(1);
		await waitFor(() => expect(screen.queryByRole('button', { name: /^تأیید و ارسال:/ })).toBeNull());
		expect(screen.queryByTestId('draft')).toBeNull();
		expect(screen.getByTestId('in-flight').textContent).toContain(CRM.states.queued);
	});

	it('a manual approve waits for «ثبت ارسال دستی», then the row is gone', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok());
		vi.mocked(crm.approveOutreach).mockResolvedValue({ state: 'approved' });
		vi.mocked(crm.markSentOutreach).mockResolvedValue({ state: 'sent_manual' });
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^تأیید:/ }));
		const mark = await screen.findByRole('button', { name: /^ثبت ارسال دستی:/ });
		expect(screen.queryByRole('button', { name: /^تأیید:/ })).toBeNull();
		await fireEvent.click(mark);
		await waitFor(() => expect(crm.markSentOutreach).toHaveBeenCalledWith('m'));
		await waitFor(() => expect(screen.queryByText(/متن m/)).toBeNull());
		expect(screen.queryByTestId('in-flight')).toBeNull();
	});

	it('an approved manual draft from an earlier visit shows «ثبت ارسال دستی» without a check', async () => {
		setup([draft('m', { state: 'approved' })]);
		render(Queue);
		expect(await screen.findByRole('button', { name: /^ثبت ارسال دستی:/ })).toBeInTheDocument();
		expect(crm.checkOutreach).not.toHaveBeenCalled();
	});

	it('a refusal shows its Persian message, keeps the row and re-checks it', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockResolvedValueOnce(ok()).mockResolvedValueOnce({ ok: false, code: 'cap_daily', recipient_masked: null, channel: 'manual', version: 3, body: 'متن m' });
		vi.mocked(crm.approveOutreach).mockResolvedValue({ refused: 'cap_daily' });
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^تأیید:/ }));
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain(refusalMessage('cap_daily')));
		// The reason shows once, not as a notice and again as the check's reason.
		expect(r.textContent!.split(refusalMessage('cap_daily'))).toHaveLength(2);
		expect(within(r).queryByRole('button', { name: /^تأیید:/ })).toBeNull();
	});

	it('stale_draft re-checks that row and offers approve again at the new version', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach)
			.mockResolvedValueOnce(ok({ version: 3, body: 'متن قدیمی' }))
			.mockResolvedValueOnce(ok({ version: 4, body: 'متن تازه' }));
		vi.mocked(crm.approveOutreach).mockResolvedValueOnce({ refused: 'stale_draft' }).mockResolvedValueOnce({ state: 'approved' });
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^تأیید:/ }));
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain(refusalMessage('stale_draft')));
		expect(crm.checkOutreach).toHaveBeenCalledTimes(2);
		// The new body is on screen before approve is offered again, and the old one is gone.
		expect(r.textContent).toContain('متن تازه');
		expect(r.textContent).not.toContain('متن قدیمی');
		await fireEvent.click(within(r).getByRole('button', { name: /^تأیید:/ }));
		await waitFor(() => expect(crm.approveOutreach).toHaveBeenLastCalledWith('m', 4));
	});

	it('shows the checked body, not the listed one', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok({ body: 'متن دقیق\nلغو ۱۱' }));
		render(Queue);
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain('لغو ۱۱'));
		expect(r.textContent).not.toContain('متن m');
	});

	it('says so on the row when the check call fails', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockRejectedValue(new Error('boom'));
		render(Queue);
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain(CRM.checkFailed));
		expect(within(r).queryByRole('button', { name: /^تأیید:/ })).toBeNull();
	});

	it('shows the honest notes: quiet hours on every row, no cancel after queueing on bale and sms', async () => {
		setup([draft('s', { channel: 'sms' }), draft('m')]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy());
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		for (const r of rows) expect(r.textContent).toContain(CRM.quietNote);
		const by = (t: string) => rows.find((r) => r.textContent?.includes(t))!;
		await waitFor(() => expect(by('متن s').textContent).toContain(CRM.queuedNote));
		expect(by('متن m').textContent).not.toContain(CRM.queuedNote);
	});

	it('a forbidden approve says so in Persian and keeps the row', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok());
		vi.mocked(crm.approveOutreach).mockRejectedValue(new Problem({ status: 403, title: 'x', code: 'auth.forbidden' } as never));
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^تأیید:/ }));
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(r.textContent).toContain(CRM.noApprovePermission));
		expect(r.textContent).toContain('متن m');
	});

	it('hides approve and mark-sent without the approve permission', async () => {
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'x', perms: ['crm_outreach_draft:write'] } as auth.Me);
		setup([draft('m'), draft('a', { state: 'approved' })]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok());
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		await waitFor(() => expect(crm.checkOutreach).toHaveBeenCalled());
		expect(screen.queryByRole('button', { name: /^تأیید:/ })).toBeNull();
		expect(screen.queryByRole('button', { name: /^ثبت ارسال دستی:/ })).toBeNull();
		expect(rows[0].textContent).toContain(CRM.noApprovePermission);
	});

	it('reject asks for a reason first and sends it', async () => {
		setup([draft('m')]);
		vi.mocked(crm.checkOutreach).mockResolvedValue(ok());
		vi.mocked(crm.rejectOutreach).mockResolvedValue({ state: 'rejected' });
		render(Queue);
		await fireEvent.click(await screen.findByRole('button', { name: /^رد:/ }));
		expect(crm.rejectOutreach).not.toHaveBeenCalled();
		const dialog = await screen.findByRole('dialog');
		const confirm = within(dialog).getByRole('button', { name: CRM.reject });
		expect(confirm).toBeDisabled();
		await fireEvent.input(within(dialog).getByLabelText(new RegExp(CRM.rejectReason)), { target: { value: 'لحن بد' } });
		await fireEvent.click(confirm);
		await waitFor(() => expect(crm.rejectOutreach).toHaveBeenCalledWith('m', 'لحن بد'));
		await waitFor(() => expect(screen.queryByText(/متن m/)).toBeNull());
		expect(screen.queryByTestId('in-flight')).toBeNull();
	});

	it('does not render an empty opportunity quote or an empty code', async () => {
		setup([draft('x', { opportunity: 'zz' })]);
		vi.mocked(crm.checkOutreach).mockResolvedValue({ ok: false, recipient_masked: null, channel: 'manual', version: 3, body: 'متن m' });
		render(Queue);
		const r = await screen.findByTestId('draft');
		await waitFor(() => expect(within(r).queryByText(CRM.rowChecking)).toBeNull());
		expect(r.textContent).not.toContain('«»');
		expect(r.textContent).not.toContain('کد: )');
		expect(r.textContent).not.toContain(CRM.notOk);
	});

	it('shows the empty state and the error state', async () => {
		setup([draft('x', { state: 'rejected' })]);
		const { unmount } = render(Queue);
		expect(await screen.findByText(CRM.queueEmpty)).toBeInTheDocument();
		unmount();
		vi.mocked(entities.listEntities).mockRejectedValue(new Error('down'));
		render(Queue);
		expect(await screen.findByRole('alert')).toBeInTheDocument();
	});

	it('does not touch anything when the CRM is off', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		render(Queue);
		expect(await screen.findByText(CRM.off)).toBeInTheDocument();
		expect(crm.reconcileOutreach).not.toHaveBeenCalled();
	});
});

describe('follow-up pulse in the queue', () => {
	it('queue shows a follow-up badge for a pulse draft', async () => {
		setup([draft('d1', { reason: 'پیگیری خودکار' }), draft('d2', { reason: 'چیز دیگر' })]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy());
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		const withBadge = rows.filter((r) => r.textContent?.includes(CRM.followupBadge));
		expect(withBadge).toHaveLength(1);
		expect(withBadge[0].textContent).toContain('متن d1');
	});

	it('settings form saves the pulse fields and refuses a bad max', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, pulse_enabled: true, followup_asset_tag: 'follow-1', max_followups: 3, stale_days: 20 });
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
		await fireEvent.input(screen.getByLabelText(CRM.maxFollowups), { target: { value: '11' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsBadNumber(CRM.maxFollowups, 0, 10));
		expect(crm.setOutreachSettings).not.toHaveBeenCalled();
		await fireEvent.input(screen.getByLabelText(CRM.maxFollowups), { target: { value: '3' } });
		await fireEvent.input(screen.getByLabelText(CRM.staleDays), { target: { value: '20' } });
		await fireEvent.input(screen.getByLabelText(CRM.followupTag), { target: { value: 'follow-1' } });
		await fireEvent.click(screen.getByLabelText(new RegExp(CRM.pulseEnabled)));
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() =>
			expect(crm.setOutreachSettings).toHaveBeenCalledWith({ pulse_enabled: true, followup_asset_tag: 'follow-1', max_followups: 3, stale_days: 20 })
		);
	});

	it('shows a server refusal returned as a normal result and keeps the form', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ refused: 'stale_days_range' });
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
		await fireEvent.input(screen.getByLabelText(CRM.staleDays), { target: { value: '5' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.refusals.stale_days_range);
		expect((screen.getByLabelText(CRM.staleDays) as HTMLInputElement).value).toBe('5');
	});
});

describe('outreach settings in the queue', () => {
	const open = async () => {
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
	};

	it('refuses a cleared number and a non-https link before calling the server', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		await open();
		await fireEvent.input(screen.getByLabelText(CRM.dailyCap), { target: { value: '' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsBadNumber(CRM.dailyCap, 1, 1000));
		await fireEvent.input(screen.getByLabelText(CRM.dailyCap), { target: { value: '5' } });
		await fireEvent.input(screen.getByLabelText(CRM.linkBase), { target: { value: 'http://x.ir' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsBadLink);
		expect(crm.setOutreachSettings).not.toHaveBeenCalled();
	});

	it('refuses equal quiet hours, a long opt-out line and a bad timezone, and trims the link', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, link_base: 'https://t.ir' });
		await open();
		await fireEvent.input(screen.getByLabelText(CRM.quietFrom), { target: { value: '9' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsQuietEqual);
		await fireEvent.input(screen.getByLabelText(CRM.quietFrom), { target: { value: '21' } });
		await fireEvent.input(screen.getByLabelText(CRM.timezone), { target: { value: 'x'.repeat(65) } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsBadTimezone);
		await fireEvent.input(screen.getByLabelText(CRM.timezone), { target: { value: '' } });
		await fireEvent.input(screen.getByLabelText(CRM.optoutLine), { target: { value: 'x'.repeat(201) } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsLongLine);
		expect(crm.setOutreachSettings).not.toHaveBeenCalled();
		await fireEvent.input(screen.getByLabelText(CRM.optoutLine), { target: { value: '' } });
		await fireEvent.input(screen.getByLabelText(CRM.linkBase), { target: { value: '  https://t.ir  ' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() => expect(crm.setOutreachSettings).toHaveBeenCalledWith({ link_base: 'https://t.ir' }));
	});

	it('takes the saved baseline from what the server returned', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, link_base: 'https://stored.ir' });
		await open();
		await fireEvent.input(screen.getByLabelText(CRM.linkBase), { target: { value: 'https://example.ir' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() => expect((screen.getByLabelText(CRM.linkBase) as HTMLInputElement).value).toBe('https://stored.ir'));
	});

	it('sends only the changed fields', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, link_base: 'https://example.ir' });
		await open();
		await fireEvent.input(screen.getByLabelText(CRM.linkBase), { target: { value: 'https://example.ir' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() => expect(crm.setOutreachSettings).toHaveBeenCalledWith({ link_base: 'https://example.ir' }));
	});

	it('warns on the cold-SMS switch and refuses to enable it without an opt-out line', async () => {
		setup([], []);
		await open();
		expect(screen.getByText(CRM.coldSmsWarning)).toBeInTheDocument();
		await fireEvent.click(screen.getByLabelText(new RegExp(CRM.coldSms)));
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByText(CRM.coldSmsNeedsLine)).toBeInTheDocument();
		expect(crm.setOutreachSettings).not.toHaveBeenCalled();
	});

	it('enables cold SMS together with a line, and shows a server refusal in Persian', async () => {
		setup([], []);
		vi.mocked(crm.setOutreachSettings).mockRejectedValue(new Problem({ status: 400, title: 'x', code: 'validation' } as never));
		await open();
		await fireEvent.click(screen.getByLabelText(new RegExp(CRM.coldSms)));
		await fireEvent.input(screen.getByLabelText(CRM.optoutLine), { target: { value: 'لغو ۱۱' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() => expect(crm.setOutreachSettings).toHaveBeenCalledWith({ cold_sms_enabled: true, optout_line: 'لغو ۱۱' }));
		expect(await screen.findByText(/[؀-ۿ]/, { selector: '[data-testid="settings-error"]' })).toBeInTheDocument();
	});
});

describe('opportunity card actions', () => {
	function pipe() {
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) => {
			if (t === 'crm_opportunity')
				return page([row('o1', { title: 'سایت', business: 'b1', stage: 'meeting' }), row('o2', { title: 'دیگری', business: 'b2', stage: 'meeting' })]);
			if (t === 'crm_growth_asset')
				return page([
					row('a1', { tag: 'intro-1', kind: 'message', status: 'approved', title: 'معرفی' }),
					row('a2', { tag: 'draft-x', kind: 'message', status: 'draft', title: 'پیش‌نویس' })
				]);
			if (t === 'crm_contact')
				return page([row('c1', { name: 'دکتر', business: 'b1', phone: '09121234567' }), row('c2', { name: 'مهندس', business: 'b2' })]);
			return page([]);
		}) as never);
	}

	it('logs a reply, with the stop box', async () => {
		pipe();
		vi.mocked(crm.logReply).mockResolvedValue({ id: 'x', next_follow_up: '', do_not_contact: true });
		render(Pipeline);
		await fireEvent.click((await screen.findAllByRole('button', { name: CRM.replyAction }))[0]);
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByLabelText(new RegExp(CRM.replyStop)));
		await fireEvent.click(within(dialog).getByRole('button', { name: CRM.save }));
		await waitFor(() => expect(crm.logReply).toHaveBeenCalledWith('o1', true));
	});

	it('logs a plain reply without stop', async () => {
		pipe();
		vi.mocked(crm.logReply).mockResolvedValue({ id: 'x', next_follow_up: '', do_not_contact: false });
		render(Pipeline);
		await fireEvent.click((await screen.findAllByRole('button', { name: CRM.replyAction }))[0]);
		await fireEvent.click(within(await screen.findByRole('dialog')).getByRole('button', { name: CRM.save }));
		await waitFor(() => expect(crm.logReply).toHaveBeenCalledWith('o1', false));
	});

	it('drafts a manual message from an approved asset only', async () => {
		pipe();
		vi.mocked(crm.draftOutreach).mockResolvedValue({ id: 'd1' });
		render(Pipeline);
		await fireEvent.click((await screen.findAllByRole('button', { name: CRM.draftAction }))[0]);
		const dialog = await screen.findByRole('dialog');
		const asset = (await within(dialog).findByLabelText(CRM.draftAsset)) as HTMLSelectElement;
		await waitFor(() => expect(asset.options.length).toBeGreaterThan(1));
		expect([...asset.options].map((o) => o.value)).toEqual(['', 'intro-1']);
		await fireEvent.change(asset, { target: { value: 'intro-1' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: CRM.draftCreate }));
		await waitFor(() => expect(crm.draftOutreach).toHaveBeenCalledWith({ opportunity: 'o1', asset_tag: 'intro-1', channel: 'manual' }));
	});

	it('needs a contact for sms and passes it', async () => {
		pipe();
		vi.mocked(crm.draftOutreach).mockResolvedValue({ refused: 'demo_missing' });
		render(Pipeline);
		await fireEvent.click((await screen.findAllByRole('button', { name: CRM.draftAction }))[0]);
		const dialog = await screen.findByRole('dialog');
		const asset = (await within(dialog).findByLabelText(CRM.draftAsset)) as HTMLSelectElement;
		await waitFor(() => expect(asset.options.length).toBeGreaterThan(1));
		await fireEvent.change(asset, { target: { value: 'intro-1' } });
		await fireEvent.change(within(dialog).getByLabelText(CRM.channel), { target: { value: 'sms' } });
		const create = within(dialog).getByRole('button', { name: CRM.draftCreate });
		expect(create).toBeDisabled();
		await fireEvent.change(within(dialog).getByLabelText(CRM.draftContact), { target: { value: 'c1' } });
		await fireEvent.click(create);
		await waitFor(() =>
			expect(crm.draftOutreach).toHaveBeenCalledWith({ opportunity: 'o1', asset_tag: 'intro-1', channel: 'sms', contact: 'c1' })
		);
		expect(await within(dialog).findByText(refusalMessage('demo_missing'))).toBeInTheDocument();
	});

	it('a second opportunity of another business shows only its own contacts', async () => {
		pipe();
		render(Pipeline);
		const open = async (i: number) => {
			await fireEvent.click((await screen.findAllByRole('button', { name: CRM.draftAction }))[i]);
			const dialog = await screen.findByRole('dialog');
			await fireEvent.change(within(dialog).getByLabelText(CRM.channel), { target: { value: 'sms' } });
			const sel = (await within(dialog).findByLabelText(CRM.draftContact)) as HTMLSelectElement;
			await waitFor(() => expect(sel.options.length).toBeGreaterThan(1));
			return { dialog, names: [...sel.options].map((o) => o.textContent) };
		};
		const a = await open(0);
		expect(a.names).toEqual([CRM.choose, 'دکتر']);
		await fireEvent.click(within(a.dialog).getByRole('button', { name: CRM.cancel }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		const b = await open(1);
		expect(b.names).toEqual([CRM.choose, 'مهندس']);
	});
});

describe('referral badge and settings (#415)', () => {
	it('isReferral matches exactly the marker prefix and never a follow-up', () => {
		expect(isReferral('درخواست معرفی')).toBe(true);
		expect(isReferral('درخواست معرفی: دلیل رد')).toBe(true);
		expect(isReferral('پیگیری خودکار')).toBe(false);
		expect(isFollowUp('درخواست معرفی')).toBe(false);
		expect(isReferral(undefined)).toBe(false);
	});

	it('the badge shows on exactly the referral draft and never beside the follow-up badge', async () => {
		setup([draft('d1', { reason: 'درخواست معرفی' }), draft('d2', { reason: 'پیگیری خودکار' }), draft('d3', { reason: 'چیز دیگر' })]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy());
		render(Queue);
		const rows = await screen.findAllByTestId('draft');
		const withBadge = rows.filter((r) => r.textContent?.includes(CRM.referralBadge));
		expect(withBadge).toHaveLength(1);
		expect(withBadge[0].textContent).toContain('متن d1');
		expect(withBadge[0].textContent).not.toContain(CRM.followupBadge);
	});

	it('validates the referral days range and tag client-side', () => {
		expect(settingsError({ ...DEFAULT_SETTINGS, referral_after_days: 0 })).toBe(CRM.settingsBadNumber(CRM.referralAfterDays, 1, 365));
		expect(settingsError({ ...DEFAULT_SETTINGS, referral_after_days: 366 })).toBe(CRM.settingsBadNumber(CRM.referralAfterDays, 1, 365));
		expect(settingsError({ ...DEFAULT_SETTINGS, referral_asset_tag: 'Bad Tag' })).toBe(CRM.settingsBadReferralTag);
		expect(settingsError({ ...DEFAULT_SETTINGS, referral_asset_tag: 'ask-1', referral_after_days: 45 })).toBeNull();
	});

	it('the form patches only the changed referral fields', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, referral_asset_tag: 'ask-1', referral_after_days: 45 });
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
		await fireEvent.input(screen.getByLabelText(CRM.referralAfterDays), { target: { value: '0' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.settingsBadNumber(CRM.referralAfterDays, 1, 365));
		expect(crm.setOutreachSettings).not.toHaveBeenCalled();
		await fireEvent.input(screen.getByLabelText(CRM.referralAfterDays), { target: { value: '45' } });
		await fireEvent.input(screen.getByLabelText(CRM.referralTag), { target: { value: 'ask-1' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		await waitFor(() => expect(crm.setOutreachSettings).toHaveBeenCalledWith({ referral_asset_tag: 'ask-1', referral_after_days: 45 }));
	});

	it('shows a referral_days_range refusal and keeps the form', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ refused: 'referral_days_range' });
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
		await fireEvent.input(screen.getByLabelText(CRM.referralAfterDays), { target: { value: '5' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.refusals.referral_days_range);
		expect((screen.getByLabelText(CRM.referralAfterDays) as HTMLInputElement).value).toBe('5');
	});

	it('has Persian copy for every new refusal code', () => {
		for (const c of ['already_closed', 'value_negative', 'referral_days_range', 'referral_tag_shape']) {
			expect(CRM.refusals[c]).toBeTruthy();
		}
	});
});

describe('close a deal by hand (#415)', () => {
	const opps = (stage: string, extra: D = {}) => [{ id: 'o1', version: 2, data: { title: 'سایت', stage, estimated_value_rial: 5000000, ...extra } }];
	function board(stages: string[]) {
		vi.mocked(mods.modules).mockResolvedValue([
			{ id: 'crm', enabled: true, entities: [{ type: 'crm_opportunity', schema: { properties: {} } }] } as unknown as ModuleInfo
		]);
		vi.mocked(entities.listEntities).mockImplementation((async (t: string) =>
			t === 'crm_opportunity'
				? page(stages.map((st, i) => ({ id: `o${i + 1}`, version: 2, data: { title: `فرصت ${i + 1}`, stage: st } })))
				: page([])) as never);
	}

	it('offers to record a payment only on open opportunities, not won, lost or onboarding', async () => {
		board(['proposal', 'payment_received', 'lost', 'onboarding', 'discovered']);
		render(Pipeline);
		await screen.findAllByTestId('opportunity');
		expect(screen.getAllByRole('button', { name: CRM.closeDeal })).toHaveLength(2);
	});

	it('offers no way to record a payment on a site that is not rial, and says why once', async () => {
		board(['proposal', 'discovered']);
		for (const currency of ['EUR', '']) {
			session.currency = currency;
			const { unmount } = render(Pipeline);
			await screen.findAllByTestId('opportunity');
			expect(screen.queryAllByRole('button', { name: CRM.closeDeal })).toHaveLength(0);
			if (currency) expect(screen.getByRole('status')).toHaveTextContent(MONEY.closed);
			unmount();
		}
		session.currency = 'IRR';
	});

	const open = async () => {
		await fireEvent.click(await screen.findByRole('button', { name: CRM.closeDeal }));
		return screen.findByRole('dialog');
	};
	const type = (label: string, value: string) => fireEvent.input(screen.getByLabelText(label, { exact: false }), { target: { value } });
	// The card behind has a button of the same name: look inside the dialog.
	const button = () => document.querySelector<HTMLButtonElement>('button[form="crm-close"]') as HTMLButtonElement;
	const submit = () => fireEvent.click(button());
	/** Amount, today and a tracking number: complete evidence. */
	async function fill(amount = '۲۵۰٬۰۰۰', reference = 'trk-1') {
		await type(CRM.closeDealAmount, amount);
		await fireEvent.click(screen.getByLabelText(CRM.paymentDay));
		await fireEvent.click(await screen.findByRole('button', { name: KIT.today }));
		await type(CRM.paymentReference, reference);
	}

	it('records the payment in rials with its day and proof, after the confirmation text', async () => {
		board(['proposal']);
		vi.mocked(crm.recordPayment).mockResolvedValue({ recorded: true, stage: 'payment_received' });
		render(Pipeline);
		await open();
		expect(screen.getByText(CRM.closeDealConfirm)).toBeInTheDocument();
		await fill();
		await submit();
		await waitFor(() => expect(crm.recordPayment).toHaveBeenCalledWith('o1', { amount_rial: 2500000, paid_on: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/), reference: 'trk-1' }));
		await waitFor(() => expect(vi.mocked(entities.listEntities).mock.calls.filter((c) => c[0] === 'crm_opportunity')).toHaveLength(2));
	});

	it('does not call the server with an amount, a day or a proof missing', async () => {
		board(['proposal']);
		render(Pipeline);
		await open();
		await type(CRM.closeDealAmount, '۱۵۰۰');
		expect(button()).toBeDisabled();
		await fireEvent.submit(document.getElementById('crm-close') as HTMLFormElement);
		expect(await screen.findByRole('alert')).toHaveTextContent(CRM.paymentIncomplete);
		expect(crm.recordPayment).not.toHaveBeenCalled();
	});

	it('stays open with what was typed after a refusal, and does not reload', async () => {
		board(['proposal']);
		vi.mocked(crm.recordPayment).mockResolvedValue({ refused: 'reference_used' });
		render(Pipeline);
		await open();
		await fill('۱۵۰۰');
		await submit();
		expect(await screen.findByRole('alert')).toHaveTextContent(CRM.refusals.reference_used);
		expect((screen.getByLabelText(CRM.closeDealAmount, { exact: false }) as HTMLInputElement).value).toBe('۱۵۰۰');
		expect(button()).toBeEnabled();
		expect(vi.mocked(entities.listEntities).mock.calls.filter((c) => c[0] === 'crm_opportunity')).toHaveLength(1);
	});

	it('records once however often Enter is pressed, and opens clean after Cancel', async () => {
		board(['proposal']);
		let finish: (v: { recorded: true; stage: string }) => void = () => {};
		vi.mocked(crm.recordPayment).mockReturnValue(new Promise((r) => (finish = r)) as never);
		render(Pipeline);
		await open();
		await fill();
		const form = document.getElementById('crm-close') as HTMLFormElement;
		await fireEvent.submit(form);
		await fireEvent.submit(form);
		expect(crm.recordPayment).toHaveBeenCalledTimes(1);
		finish({ recorded: true, stage: 'payment_received' });
		await waitFor(() => expect(button()).toBeNull());
		await open();
		expect((screen.getByLabelText(CRM.closeDealAmount, { exact: false }) as HTMLInputElement).value).toBe('');
		expect(screen.queryByRole('alert')).toBeNull();
	});
});

describe('referral tag refusal copy (#415)', () => {
	it('the client check and the server refusal share one string', () => {
		expect(CRM.refusals.referral_tag_shape).toBe(CRM.settingsBadReferralTag);
	});

	it('shows the referral_tag_shape refusal from the server', async () => {
		setup([], [row('s1', { ...DEFAULT_SETTINGS })]);
		vi.mocked(crm.setOutreachSettings).mockResolvedValue({ refused: 'referral_tag_shape' });
		render(Queue);
		await screen.findByText(CRM.queueEmpty);
		await fireEvent.click(screen.getByText(CRM.settingsTitle));
		await fireEvent.input(screen.getByLabelText(CRM.referralTag), { target: { value: 'ask-1' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.settingsSave }));
		expect(await screen.findByTestId('settings-error')).toHaveTextContent(CRM.refusals.referral_tag_shape);
		expect((screen.getByLabelText(CRM.referralTag) as HTMLInputElement).value).toBe('ask-1');
	});
});

describe('a queue that may only be read', () => {
	it('shows the drafts with no approval, no rejection and dead settings', async () => {
		setup([draft('s', { channel: 'sms' }), draft('m')]);
		vi.mocked(crm.checkOutreach).mockImplementation(checkBy());
		render(Queue, { context: readOnlyContext() });
		expect(await screen.findAllByTestId('draft')).toHaveLength(2);
		expect(reachable()).toEqual([]);
	});
});
