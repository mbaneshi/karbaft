import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/api/wallet')>();
	return { ...real, wallet: vi.fn(), walletLedger: vi.fn() };
});

vi.mock('$lib/api/site', async (orig) => {
	const real = await orig<typeof import('$lib/api/site')>();
	return { ...real, siteInfo: vi.fn() };
});

vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
vi.mock('$lib/api/aiUsage', () => ({ aiInvocations: vi.fn() }));

import * as api from '$lib/api/wallet';
import * as ai from '$lib/api/aiUsage';
import * as site from '$lib/api/site';
import { typedOperator } from '$lib/operatorName';
import { Problem } from '$lib/api';
import { USAGE } from '$lib/messages/usage';
import { rial } from '$lib/messages';
import type { LedgerEntry, WalletStatus } from '$lib/types';
import Page from './+page.svelte';

const prepaid: WalletStatus = {
	mode: 'prepaid',
	balance_rial: 197000,
	held_rial: 50000,
	available_rial: 147000,
	holds: [{ id: 3, at: '2026-12-07T10:00:00.000Z', amount_rial: 50000, capability: 'ai', expires_at: '2026-12-07T10:15:00.000Z' }],
	totals: [{ capability: 'ai', spent_rial: 3000, quantity: 1000, uses: 1 }],
	prices: {
		ai_hold_rial: 50000,
		min_charge_rial: 700,
		ai_markup_percent: 20,
		ai_models: [{ model: 'gpt-4o-mini', prompt_per_1k_rial: 300, completion_per_1k_rial: 1200 }],
		units: []
	},
	prices_source: 'operator'
};

function entry(id: number, kind: LedgerEntry['kind'], amount: number): LedgerEntry {
	return {
		id,
		at: '2026-12-07T10:00:00.000Z',
		kind,
		amount_rial: amount,
		capability: kind === 'topup' ? null : 'ai',
		provider: null,
		unit: null,
		quantity: null,
		ref: null,
		hold_id: null,
		actor: 'system',
		note: null
	};
}

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(ai.aiInvocations).mockResolvedValue({ items: [] });
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'نمونه', operator_name: 'ارائه‌دهندهٔ نمونه', bale_bot: false });
});

describe('usage page', () => {
	it('shows the balance, totals per capability, holds and the ledger', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [entry(2, 'capture', 3000), entry(1, 'topup', 200000)], next: null });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('balance')).toHaveTextContent(rial(197000)));
		expect(screen.getAllByText(USAGE.capabilities.ai).length).toBeGreaterThan(0);
		expect(await screen.findByText(USAGE.kinds.topup)).toBeInTheDocument();
		expect(screen.getByText(USAGE.kinds.capture)).toBeInTheDocument();
		expect(screen.queryByText(USAGE.freeMode)).not.toBeInTheDocument();
		// One page only: no pager.
		expect(screen.queryByRole('navigation', { name: new RegExp(USAGE.ledgerTitle) })).not.toBeInTheDocument();
	});

	it('used per capability: every row at once, the money as the wallet writes it; nothing used is one line', async () => {
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		const many = Array.from({ length: 12 }, (_, i) => ({ capability: `c${i}`, spent_rial: 3000, quantity: 1000, uses: i }));
		vi.mocked(api.wallet).mockResolvedValue({ ...prepaid, totals: many });
		const first = render(Page);
		const part = await screen.findByRole('region', { name: USAGE.totalsTitle });
		const rows = within(part).getAllByRole('row').slice(1);
		expect(rows).toHaveLength(12);
		expect([...rows[1].querySelectorAll('th, td')].map((c) => c.textContent?.trim())).toEqual(['c1', rial(3000), '۱', '۱٬۰۰۰']);
		first.unmount();
		vi.mocked(api.wallet).mockResolvedValue({ ...prepaid, totals: [], holds: [] });
		render(Page);
		for (const title of [USAGE.totalsTitle, USAGE.holdsTitle]) {
			const none = await screen.findByRole('region', { name: title });
			expect(within(none).getByText(USAGE.empty).tagName).toBe('P');
			expect(within(none).queryByRole('table')).toBeNull();
			expect(none.querySelector('.empty')).toBeNull();
		}
	});

	it('shows the prices read-only, with no way to edit them', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		render(Page);
		const prices = await screen.findByRole('region', { name: USAGE.pricesTitle });
		expect(prices).toHaveTextContent(rial(700));
		expect(prices).toHaveTextContent('gpt-4o-mini');
		expect(prices.querySelector('input, form, button')).toBeNull();
	});

	it('names the operator from site info, never a fixed brand (S2)', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		render(Page);
		await waitFor(() =>
			expect(screen.getByTestId('prices-hint')).toHaveTextContent(USAGE.pricesHint('ارائه‌دهندهٔ نمونه'))
		);
		expect(screen.getByTestId('prices-hint')).not.toHaveTextContent('کاربافت');
	});

	it('keeps a neutral operator name when site info fails', async () => {
		vi.mocked(site.siteInfo).mockRejectedValue(new Error('offline'));
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		render(Page);
		await waitFor(() =>
			expect(screen.getByTestId('prices-hint')).toHaveTextContent(USAGE.pricesHint(USAGE.operatorFallback))
		);
	});

	it('explains free mode', async () => {
		vi.mocked(api.wallet).mockResolvedValue({ ...prepaid, mode: 'free', balance_rial: 0, held_rial: 0, available_rial: 0, holds: [], totals: [] });
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		render(Page);
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(USAGE.freeMode));
	});

	it('pages the ledger', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger)
			.mockResolvedValueOnce({ items: [entry(5, 'hold', 50000)], next: 5 })
			.mockResolvedValueOnce({ items: [entry(4, 'adjust', 10)], next: null });
		render(Page);
		const pager = await screen.findByRole('navigation', { name: new RegExp(USAGE.ledgerTitle) });
		await waitFor(() => expect(within(pager).getByRole('button', { name: 'صفحهٔ بعد' })).toBeEnabled());
		await fireEvent.click(within(pager).getByRole('button', { name: 'صفحهٔ بعد' }));
		await waitFor(() => expect(api.walletLedger).toHaveBeenLastCalledWith(5));
		await waitFor(() => expect(screen.getByText(USAGE.kinds.adjust)).toBeInTheDocument());
	});

	it('shows a Persian error when loading fails', async () => {
		vi.mocked(api.wallet).mockRejectedValue(
			new Problem({ status: 403, title: 'Forbidden', detail: 'x', code: 'auth.forbidden' })
		);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		render(Page);
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('اجازه‌ی این کار را ندارید.'));
	});

	it('usage lists invocations with status, model, tokens, estimated cost and charge, never message text', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [], next: null });
		const base = {
			turn_ref: 't1', call_index: 0, conversation_id: 'c1', actor_sub: 'u', agent_sub: 'a', provider: 'avalai',
			cached_tokens: 0, reasoning_tokens: 0, list_price_rial: 900, currency: 'IRR', latency_ms: 120, tool_call_names: []
		};
		vi.mocked(ai.aiInvocations).mockResolvedValue({
			items: [
				{ ...base, id: 1, at: '2026-12-09T10:00:00Z', model: 'gpt-4o-mini', prompt_tokens: 1200, completion_tokens: 340, estimated_cost_rial: 750, customer_charge_rial: 900, status: 'ok', error_category: null,
					content: 'SECRET-PROMPT-TEXT', text: 'SECRET-REPLY-TEXT' } as never,
				{ ...base, id: 2, at: '2026-12-09T10:05:00Z', model: 'gpt-4o-mini', prompt_tokens: null, completion_tokens: null, estimated_cost_rial: null, customer_charge_rial: 0, status: 'error', error_category: 'quota' }
			]
		});
		render(Page);
		const table = await screen.findByRole('grid', { name: USAGE.aiCallsTitle });
		await waitFor(() => expect(within(table).getByText(USAGE.aiStatuses.ok)).toBeInTheDocument());
		expect(within(table).getAllByText('gpt-4o-mini').length).toBe(2);
		expect(table).toHaveTextContent((1200).toLocaleString('fa-IR'));
		expect(table).toHaveTextContent((340).toLocaleString('fa-IR'));
		expect(table).toHaveTextContent(rial(750));
		expect(table).toHaveTextContent(rial(900));
		expect(table).toHaveTextContent(USAGE.aiErrors.quota);
		expect(document.body).not.toHaveTextContent('SECRET-PROMPT-TEXT');
		expect(document.body).not.toHaveTextContent('SECRET-REPLY-TEXT');
	});
});

describe('a sold feature on the usage page', () => {
	it('is named by its module and its period, never by its key', async () => {
		const shop = 'feature:module:shop';
		vi.mocked(api.wallet).mockResolvedValue({
			...prepaid,
			totals: [{ capability: shop, spent_rial: 700, quantity: 1, uses: 1 }],
			prices: {
				...prepaid.prices,
				units: [
					{ capability: shop, unit: '30d', rial_per_unit: 700 },
					{ capability: 'feature:module:crm', unit: '365d', rial_per_unit: 900 }
				]
			}
		});
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [{ ...entry(1, 'capture', 700), capability: shop }], next: null });
		render(Page);
		await screen.findByText(USAGE.kinds.capture);
		expect(screen.getAllByText(USAGE.features.shop).length).toBeGreaterThanOrEqual(3);
		expect(screen.getByText(USAGE.features.crm)).toBeInTheDocument();
		expect(document.body.textContent).toContain(USAGE.units['30d']);
		expect(document.body.textContent).toContain(USAGE.units['365d']);
		expect(document.body.textContent).not.toMatch(/feature:|30d|365d/);
	});
});

describe('a bought feature', () => {
	it('says its period on the ledger row', async () => {
		vi.mocked(api.wallet).mockResolvedValue(prepaid);
		const bought: LedgerEntry = { ...entry(3, 'capture', 700), capability: 'feature:module:crm', unit: '365d', quantity: 1 };
		vi.mocked(api.walletLedger).mockResolvedValue({ items: [bought], next: null });
		render(Page);
		expect(await screen.findByText(`${USAGE.features.crm} (${USAGE.units['365d']})`)).toBeInTheDocument();
	});

	it('takes our default word for no name at all', async () => {
		expect(typedOperator('ارائه‌دهندهٔ سرویس')).toBe('');
		expect(typedOperator('رهنما')).toBe('رهنما');
	});
});
