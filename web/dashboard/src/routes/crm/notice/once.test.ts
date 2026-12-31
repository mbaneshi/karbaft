import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { faDigits } from '$lib/components/digits';
import { KIT } from '$lib/messages/kit';
import { CRM } from '../messages';
import Page from './+page.svelte';

/**
 * A notice goes to each client once, whatever the line does. The server here is
 * the real one's rule (`crm/src/notice.rs`): a key it knows adds nobody and says
 * "fine" whoever is asked for now; with another text it is an error on `key`. Who
 * has said no since is left out when it is sent, not when it is chosen.
 */
type Input = { key: string; kind: string; body: string; businesses: string[] };
let notices: { key: string; body: string; to: string[] }[];
let line: ('answer lost' | 'never arrived')[];
let saidNo: string[];
let failed: string[];
let unknown: string[];
const NAMES: Record<string, string> = { b1: 'کلینیک الف', b2: 'کلینیک ب', b3: 'کلینیک ب' };
/** How often each client gets a message with this text. */
const got = (body: string) => Object.fromEntries(Object.keys(NAMES).map((b) => [b, notices.filter((n) => n.body === body && n.to.includes(b)).length]));

function send(i: Input) {
	const next = line.shift();
	if (next === 'never arrived') throw new TypeError('Failed to fetch');
	const old = notices.find((n) => n.key === i.key);
	if (old && old.body !== i.body) throw new Problem({ status: 422, title: 't', detail: 'd', code: 'validation', error_codes: { key: 'invalid' } });
	if (!old) notices.push({ key: i.key, body: i.body, to: i.businesses.filter((b) => !saidNo.includes(b)) });
	if (next === 'answer lost') throw new TypeError('Failed to fetch');
	return { accepted: old?.to.length ?? notices.at(-1)!.to.length, left_out: [] };
}

beforeEach(() => {
	localStorage.clear();
	notices = [];
	line = [];
	saidNo = [];
	failed = [];
	unknown = [];
	vi.useRealTimers();
	vi.mocked(runCommand).mockReset();
	vi.mocked(runCommand).mockImplementation((async (name: string, i: Input) => {
		if (name === 'crm.notice.send') return send(i);
		if (name === 'crm.notice.clients')
			return { clients: Object.entries(NAMES).map(([business, name]) => ({ business, name, category: '', channel: 'sms', why: null })), daily_cap: 20, sms_part_rial: 900 };
		if (name === 'crm.notice.preview')
			return { recipients: i.businesses.map((business) => ({ business, name: NAMES[business], channel: 'sms', text: i.body })), left_out: [], sms_parts: 1, cost_rial: 900, daily_cap: 20 };
		const n = i.key ? notices.find((x) => x.key === i.key) : notices.at(-1);
		return { key: n?.key ?? null, messages: (n?.to ?? []).map((business) => ({ business, name: NAMES[business], channel: 'sms', state: failed.includes(business) ? 'failed' : unknown.includes(business) ? 'unknown' : 'waiting', why: null })) };
	}) as never);
});

const boxes = () => screen.getAllByRole<HTMLInputElement>('checkbox');
const chosen = () => boxes().flatMap((b, i) => (b.checked ? [`b${i + 1}`] : []));
async function choose(...ids: string[]) {
	await screen.findAllByRole('checkbox');
	for (const [i, b] of boxes().entries()) if (b.checked !== ids.includes(`b${i + 1}`)) await fireEvent.click(b);
}
const write = (text: string) => fireEvent.input(screen.getByRole('textbox', { name: CRM.noticeText }), { target: { value: text } });
async function press(n: number) {
	const before = vi.mocked(runCommand).mock.calls.filter(([c]) => c === 'crm.notice.send').length;
	const name = CRM.noticeSend(faDigits(n));
	await waitFor(() => expect(screen.getByRole('button', { name })).toBeEnabled());
	await fireEvent.click(screen.getByRole('button', { name }));
	await fireEvent.click(screen.getAllByRole('button', { name }).at(-1)!);
	await waitFor(() => expect(vi.mocked(runCommand).mock.calls.filter(([c]) => c === 'crm.notice.send').length).toBe(before + 1));
	await new Promise((done) => setTimeout(done, 5));
}
const see = async (n: number) => fireEvent.click(screen.getByRole('button', { name: CRM.noticePreview(faDigits(n)) }));

describe('a notice goes to each client once, whatever the line does', () => {
	it('the answer is lost and it is sent again: each client gets it once', async () => {
		render(Page);
		line = ['answer lost'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		expect(screen.getByRole('alert')).toHaveTextContent(KIT.notKnown);
		await press(2);
		expect(got('سلام')).toEqual({ b1: 1, b2: 1, b3: 0 });
		expect(screen.queryByRole('alert')).toBeNull();
		expect(screen.queryByTestId('notice-preview')).toBeNull();
	});

	it('the page is opened anew in between: still once', async () => {
		render(Page);
		line = ['answer lost'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		cleanup();
		render(Page);
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		expect(got('سلام')).toEqual({ b1: 1, b2: 1, b3: 0 });
	});

	it('it never arrived: sent again it goes, once', async () => {
		render(Page);
		line = ['never arrived'];
		await choose('b1'); await write('سلام'); await see(1); await press(1);
		await press(1);
		expect(got('سلام')).toEqual({ b1: 1, b2: 0, b3: 0 });
	});

	it('one more client chosen after a lost answer: told that this one was not sent, and only the new one is left to send', async () => {
		render(Page);
		line = ['answer lost'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		// b3 has the name of b2: told apart by who it is, not by its name.
		await choose('b1', 'b2', 'b3'); await see(3); await press(3);
		expect(screen.getByRole('alert')).toHaveTextContent(KIT.earlier);
		expect(got('سلام')).toEqual({ b1: 1, b2: 1, b3: 0 });
		expect(chosen()).toEqual(['b3']);
		expect(screen.queryByTestId('notice-preview')).toBeNull();
		await see(1); await press(1);
		expect(got('سلام')).toEqual({ b1: 1, b2: 1, b3: 1 });
	});

	it('one said no as it was sent: nobody else is offered it twice', async () => {
		render(Page);
		line = ['answer lost'];
		saidNo = ['b2'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		await press(2);
		expect(screen.getByRole('alert')).toHaveTextContent(KIT.earlier);
		expect(chosen()).toEqual(['b2']);
		expect(got('سلام')).toEqual({ b1: 1, b2: 0, b3: 0 });
	});

	it('whom it did not reach stays chosen', async () => {
		render(Page);
		line = ['answer lost'];
		failed = ['b1'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		await choose('b1', 'b2', 'b3'); await see(3); await press(3);
		expect(chosen()).toEqual(['b1', 'b3']);
	});

	it('whom it may have reached is not offered it again, and is not said to have failed', async () => {
		render(Page);
		line = ['answer lost'];
		unknown = ['b1'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		await waitFor(() => expect(screen.getByTestId('notice-result')).toHaveTextContent(CRM.noticeState.unknown));
		await choose('b1', 'b2', 'b3'); await see(3); await press(3);
		expect(chosen()).toEqual(['b3']);
	});

	it("next month's notice with the same words to the same people goes, after a lost answer today", async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date('2026-12-31T10:00:00Z'));
		render(Page);
		line = ['answer lost'];
		await choose('b1'); await write('سلام'); await see(1); await press(1);
		cleanup();
		// Within the day it is still the same one.
		vi.setSystemTime(new Date('2027-01-01T09:00:00Z'));
		render(Page);
		line = ['answer lost'];
		await choose('b1'); await write('سلام'); await see(1); await press(1);
		expect(got('سلام').b1).toBe(1);
		cleanup();
		vi.setSystemTime(new Date('2027-01-31T10:00:00Z'));
		render(Page);
		await choose('b1'); await write('سلام'); await see(1); await press(1);
		expect(got('سلام').b1).toBe(2);
	});

	it('another text after a lost answer: told, everybody stays chosen, and sent again it goes', async () => {
		render(Page);
		line = ['answer lost'];
		await choose('b1', 'b2'); await write('سلام'); await see(2); await press(2);
		await write('متن دیگر'); await see(2); await press(2);
		expect(screen.getByRole('alert')).toHaveTextContent(KIT.earlier);
		expect(got('متن دیگر')).toEqual({ b1: 0, b2: 0, b3: 0 });
		expect(chosen()).toEqual(['b1', 'b2']);
		await see(2); await press(2);
		expect(got('متن دیگر')).toEqual({ b1: 1, b2: 1, b3: 0 });
		expect(got('سلام')).toEqual({ b1: 1, b2: 1, b3: 0 });
	});

	it('an error on another field is that error, not "the last one"', async () => {
		render(Page);
		await choose('b1'); await write('سلام'); await see(1);
		const as = vi.mocked(runCommand).getMockImplementation()!;
		vi.mocked(runCommand).mockImplementation((async (name: string, i: Input) => {
			if (name === 'crm.notice.send') throw new Problem({ status: 422, title: 't', detail: 'd', code: 'validation', error_codes: { body: 'invalid' } });
			return as(name, i as never);
		}) as never);
		await press(1);
		expect(screen.getByRole('alert')).not.toHaveTextContent(KIT.earlier);
		expect(localStorage.length).toBe(0);
	});
});
