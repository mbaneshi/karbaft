import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { beforeAll, afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const nav = vi.hoisted(() => ({ url: new URL('http://x/bazdid?from=2026-12-02&to=2026-12-08') }));
vi.mock('$app/state', () => ({ page: nav }));
vi.mock('$app/paths', () => ({ base: '' }));
const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn(async () => ({ country: 'IR' })) }));
vi.mock('$lib/api/bazdid', async (orig) => {
	const real = await orig<typeof import('$lib/api/bazdid')>();
	return {
		...real,
		overview: vi.fn(),
		pages: vi.fn(),
		sources: vi.fn(),
		devices: vi.fn(),
		places: vi.fn(),
		clicks: vi.fn(),
		paths: vi.fn(),
		live: vi.fn()
	};
});

import * as api from '$lib/api/bazdid';
import { BAZDID } from '$lib/messages/bazdid';
import { KIT_DATA } from '$lib/messages/kit-data';
import { settle } from '$lib/testing/drawing';
import Layout from './+layout.svelte';
import Overview from './+page.svelte';
import Pages from './pages/+page.svelte';
import Sources from './sources/+page.svelte';
import Devices from './devices/+page.svelte';
import Places from './places/+page.svelte';
import Clicks from './clicks/+page.svelte';
import Paths from './paths/+page.svelte';
import Live, { ago } from './live/+page.svelte';
import { rangeText } from './range';
import { SCREENS } from '$lib/screens';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const Q = '?from=2026-12-02&to=2026-12-08';
const range = { from: '2026-12-02', to: '2026-12-08' };
const report = <T>(rows: T[], more = 0) => ({ range, rows, more });

const OVERVIEW: api.Overview = {
	range,
	totals: { visitors: 210, views: 512, avg_seconds: 75, bounce_rate: 0.4 },
	trend: [
		{ day: '2026-12-07', visitors: 100, views: 250 },
		{ day: '2026-12-08', visitors: 110, views: 262 }
	],
	previous: { visitors: 150, views: 400, avg_seconds: 80, bounce_rate: 0.5 }
};

const grid = (name: string) => screen.findByRole('grid', { name });
const bodyRows = async (name: string) => {
	const g = await grid(name);
	await waitFor(() => expect(within(g).getAllByRole('row').length).toBeGreaterThan(1));
	return within(g).getAllByRole('row').slice(1);
};

beforeEach(() => {
	vi.resetAllMocks();
	nav.url = new URL(`http://x/bazdid${Q}`);
});
afterEach(() => vi.useRealTimers());

describe('bazdid layout', () => {
	const children = createRawSnippet(() => ({ render: () => '<p>child</p>' }));

	it('section links keep the range; the current one is marked', () => {
		nav.url = new URL(`http://x/bazdid/pages${Q}`);
		render(Layout, { children });
		const links = within(screen.getByRole('navigation', { name: BAZDID.sections })).getAllByRole('link');
		expect(links.map((a) => a.getAttribute('href'))).toEqual(
			['', '/pages', '/sources', '/devices', '/places', '/clicks', '/paths', '/live'].map((s) => `/bazdid${s}${Q}`)
		);
		expect(screen.getByRole('link', { name: BAZDID.section.pages })).toHaveAttribute('aria-current', 'page');
		// compare is offered only where a previous period exists
		expect(screen.queryByRole('switch', { name: BAZDID.compare })).toBeNull();
	});

	it('the compare switch writes the URL, keeping the range', async () => {
		render(Layout, { children });
		const sw = screen.getByRole('switch', { name: BAZDID.compare });
		await fireEvent.click(sw);
		expect(goto).toHaveBeenCalledWith(`/bazdid${Q}&compare=1`, { replaceState: true, keepFocus: true, noScroll: true });
	});

	it('no range control on the live screen', () => {
		nav.url = new URL('http://x/bazdid/live');
		render(Layout, { children });
		expect(screen.queryByRole('group', { name: BAZDID.range })).toBeNull();
	});
});

describe('bazdid overview', () => {
	it('is drawn from its screen document', async () => {
		vi.mocked(api.overview).mockResolvedValue(OVERVIEW);
		const { container } = render(Overview);
		await screen.findByRole('article', { name: BAZDID.visitorsTitle });
		expect(container.querySelectorAll('.view-grid')).toHaveLength(1);
	});

	it('shows the four totals and the trend; asks without compare by default', async () => {
		vi.mocked(api.overview).mockResolvedValue({ ...OVERVIEW, previous: null });
		render(Overview);
		await screen.findByRole('article', { name: BAZDID.visitorsTitle });
		expect(api.overview).toHaveBeenCalledWith({ from: '2026-12-02', to: '2026-12-08', compare: false });
		expect(screen.getByRole('article', { name: BAZDID.visitorsTitle })).toHaveTextContent('۲۱۰');
		expect(screen.getByRole('article', { name: BAZDID.views })).toHaveTextContent('۵۱۲');
		expect(screen.getByRole('article', { name: BAZDID.avgTime })).toHaveTextContent('۱:۱۵');
		expect(screen.getByRole('article', { name: BAZDID.bounce })).toHaveTextContent('۴۰');
		expect(screen.getByRole('figure', { name: new RegExp(BAZDID.trendDesc) })).toBeInTheDocument();
	});

	it('compares with the previous period when asked', async () => {
		nav.url = new URL(`http://x/bazdid${Q}&compare=1`);
		vi.mocked(api.overview).mockResolvedValue(OVERVIEW);
		render(Overview);
		await screen.findByRole('article', { name: BAZDID.visitorsTitle });
		expect(api.overview).toHaveBeenCalledWith(expect.objectContaining({ compare: true }));
		expect(screen.getByRole('article', { name: BAZDID.visitorsTitle })).toHaveTextContent('۱۵۰'); // previous
	});

	it('explains an empty range', async () => {
		vi.mocked(api.overview).mockResolvedValue({
			...OVERVIEW,
			totals: { visitors: 0, views: 0, avg_seconds: 0, bounce_rate: 0 },
			previous: null
		});
		render(Overview);
		expect(await screen.findByText(BAZDID.emptyWhy)).toBeInTheDocument();
		expect(screen.getByText(BAZDID.emptyWhy)).toHaveTextContent('GPC');
		expect(screen.queryByRole('region', { name: BAZDID.trend })).toBeNull();
	});

	it('shows an error with a retry that asks again', async () => {
		vi.mocked(api.overview).mockRejectedValueOnce(new Error('offline')).mockResolvedValue(OVERVIEW);
		render(Overview);
		const retry = (await screen.findAllByRole('button', { name: /دوباره/ }))[0];
		await fireEvent.click(retry);
		await screen.findByRole('article', { name: BAZDID.visitorsTitle });
		expect(api.overview).toHaveBeenCalledTimes(2);
	});
});

describe('bazdid overview, what the document declares', () => {
	it('names the totals', async () => {
		vi.mocked(api.overview).mockResolvedValue(OVERVIEW);
		render(Overview);
		await settle();
		const region = screen.getByRole('region', { name: BAZDID.section.overview });
		expect(within(region).getByRole('heading', { level: 2, name: BAZDID.section.overview })).toHaveClass('kit-visually-hidden');
		expect(within(region).getAllByRole('article').map((a) => a.getAttribute('aria-label'))).toEqual([
			BAZDID.visitorsTitle,
			BAZDID.views,
			BAZDID.avgTime,
			BAZDID.bounce
		]);
	});

	it('without compare shows no previous period even when the answer carries one', async () => {
		// the address has no compare; the answer holds a previous period all the same
		vi.mocked(api.overview).mockResolvedValue(OVERVIEW);
		render(Overview);
		await settle();
		const cards = screen.getAllByRole('article');
		expect(cards).toHaveLength(4);
		for (const card of cards) {
			expect(card).toHaveTextContent(KIT_DATA.noPrevious);
			expect(card).not.toHaveTextContent('۱۵۰');
		}
	});

	it('the caption is the range in the address', async () => {
		vi.mocked(api.overview).mockResolvedValue(OVERVIEW);
		const caption = rangeText({ from: '2026-12-02', to: '2026-12-08' });
		expect(caption).not.toBe('');
		render(Overview);
		await settle();
		const panel = screen.getByRole('region', { name: BAZDID.trend });
		expect(within(panel).getByText(caption)).toHaveClass('caption');
	});
});

describe('bazdid reports', () => {
	it('a document that does not follow is asked once, not again and again', async () => {
		vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
		vi.mocked(api.clicks).mockResolvedValue(report([], 0));
		render(Clicks);
		await vi.advanceTimersByTimeAsync(60_000);
		expect(api.clicks).toHaveBeenCalledTimes(1);
	});

	it('pages: every page with views, visitors, time, entries and exits', async () => {
		vi.mocked(api.pages).mockResolvedValue(
			report([
				{ path: '/blog/x', views: 90, visitors: 40, avg_seconds: 65, entries: 30, exits: 20 },
				{ path: '/', views: 120, visitors: 70, avg_seconds: 30, entries: 60, exits: 50 }
			], 3)
		);
		render(Pages);
		const rows = await bodyRows(BAZDID.topPages);
		expect(api.pages).toHaveBeenCalledWith({ from: '2026-12-02', to: '2026-12-08', limit: 200 });
		expect(rows[0]).toHaveTextContent('۱۲۰');
		expect(rows[1]).toHaveTextContent('/blog/x');
		expect(rows[1]).toHaveTextContent('۱:۰۵');
		expect(screen.getByText(BAZDID.more('۳'))).toBeInTheDocument();
	});

	it('sources: kinds as shares, and hosts with their kind', async () => {
		vi.mocked(api.sources).mockResolvedValue(
			report<api.SourceRow>([
				{ host: '', kind: 'direct', views: 50, visitors: 30 },
				{ host: 'www.google.com', kind: 'search', views: 40, visitors: 20 },
				{ host: 't.me', kind: 'social', views: 10, visitors: 8 }
			])
		);
		render(Sources);
		const hosts = await bodyRows(BAZDID.sourceHosts);
		expect(hosts[0]).toHaveTextContent(BAZDID.direct);
		expect(hosts[1]).toHaveTextContent('www.google.com');
		expect(hosts[1]).toHaveTextContent(BAZDID.sourceKind.search);
		const kinds = await bodyRows(BAZDID.sourceKinds);
		expect(kinds).toHaveLength(3);
	});

	it('devices: class, OS, browser and screen bucket, in Persian', async () => {
		const c = (key: string, views: number) => ({ key, views, visitors: views / 2 });
		vi.mocked(api.devices).mockResolvedValue({
			range,
			classes: [c('phone', 60), c('desktop', 40)],
			os: [c('android', 50), c('windows', 30)],
			browsers: [c('chrome', 70)],
			screens: [c('360-479', 44), c('1280-', 20)]
		});
		render(Devices);
		expect((await bodyRows(BAZDID.deviceClasses))[0]).toHaveTextContent('گوشی');
		expect((await bodyRows(BAZDID.os))[0]).toHaveTextContent('اندروید');
		expect((await bodyRows(BAZDID.browsers))[0]).toHaveTextContent('کروم');
		const screens = await bodyRows(BAZDID.screens);
		expect(screens[0]).toHaveTextContent('۳۶۰ تا ۴۷۹ پیکسل');
		expect(screens[1]).toHaveTextContent('۱۲۸۰ پیکسل و بیشتر');
	});

	it('places: provinces on the map, every place in the list, and the DB-IP attribution', async () => {
		vi.mocked(api.places).mockResolvedValue(
			report<api.PlaceRow>([
				{ province: 'IR-23', city: null, country: 'IR', views: 100, visitors: 50 },
				{ province: 'IR-23', city: 'تهران', country: 'IR', views: 90, visitors: 45 },
				{ province: 'IR-07', city: null, country: 'IR', views: 30, visitors: 20 },
				{ province: '', city: null, country: 'DE', views: 5, visitors: 5 },
				{ province: '', city: null, country: '', views: 2, visitors: 2 }
			])
		);
		const { container } = render(Places);
		// the world view first: countries shaded from the country totals (Iran's provinces summed)
		await waitFor(() => expect(container.querySelector('path[data-code="IR"]')).toHaveAttribute('data-step', '4'));
		expect(container.querySelector('path[data-code="DE"]')).toHaveAttribute('data-step', '0');
		expect(container.querySelector('path[data-code="BR"]')).toHaveAttribute('data-step', '-1');
		await fireEvent.click(screen.getByRole('tab', { name: BAZDID.mapIran }));
		await waitFor(() => expect(container.querySelectorAll('path[data-code^="IR-"]').length).toBe(31));
		expect(container.querySelector('path[data-code="IR-23"]')).toHaveAttribute('data-step', '4');
		expect(container.querySelector('path[data-code="IR-07"]')).toHaveAttribute('data-step', '1');
		const rows = await bodyRows(BAZDID.placeList);
		expect(rows).toHaveLength(5);
		expect(rows[0]).toHaveTextContent('کل استان تهران');
		expect(rows[1]).toHaveTextContent('شهر تهران');
		expect(rows[1]).not.toHaveTextContent('کل استان');
		expect(rows[3]).toHaveTextContent('آلمان');
		expect(rows[4]).toHaveTextContent(BAZDID.unknownPlace);
		expect(screen.getByText(BAZDID.attribution)).toHaveTextContent('DB-IP');
		expect(screen.getByText(BAZDID.attribution)).toHaveTextContent('CC BY 4.0');
	});

	it('clicks: target, kind and page; empty says what is counted', async () => {
		vi.mocked(api.clicks).mockResolvedValue(
			report<api.ClickRow>([{ path: '/', kind: 'tracked', target: 'cta-call', clicks: 12 }])
		);
		render(Clicks);
		const rows = await bodyRows(BAZDID.clickList);
		expect(rows[0]).toHaveTextContent('cta-call');
		expect(rows[0]).toHaveTextContent(BAZDID.clickKind.tracked);
	});

	it('clicks: empty explains why', async () => {
		vi.mocked(api.clicks).mockResolvedValue(report<api.ClickRow>([]));
		render(Clicks);
		expect(await screen.findByText(/data-track/)).toBeInTheDocument();
	});

	it('paths: entry pages, flows and exit pages', async () => {
		vi.mocked(api.paths).mockResolvedValue({
			range,
			sessions: 40,
			avg_session_seconds: 130,
			flows: [{ steps: ['/', '/services', '/contact'], sessions: 9 }]
		});
		vi.mocked(api.pages).mockResolvedValue(
			report([
				{ path: '/', views: 120, visitors: 70, avg_seconds: 30, entries: 60, exits: 10 },
				{ path: '/contact', views: 30, visitors: 20, avg_seconds: 30, entries: 0, exits: 25 }
			])
		);
		render(Paths);
		expect(await screen.findByRole('article', { name: BAZDID.sessionsTitle })).toHaveTextContent('۴۰');
		const entries = await bodyRows(BAZDID.entryPages);
		expect(entries).toHaveLength(1); // pages nobody entered on are left out
		const flows = await bodyRows(BAZDID.flows);
		expect(flows[0]).toHaveTextContent('/services');
		expect(flows[0]).toHaveTextContent('←');
		const exits = await bodyRows(BAZDID.exitPages);
		expect(exits[0]).toHaveTextContent('/contact');
	});
});

describe('bazdid sources past 200 hosts', () => {
	it('KNOWN FAULT: the totals per kind are summed over the rows returned, not over all of them', async () => {
		const rows = Array.from({ length: 200 }, (_, i) => ({ host: `h${i}.example`, kind: 'referral', views: 1, visitors: 1 }) as api.SourceRow);
		// 50 more hosts were left out: the chart says 200 where the truth is 250
		vi.mocked(api.sources).mockResolvedValue({ ...report<api.SourceRow>(rows), more: 50 });
		render(Sources);
		const chart = await screen.findByRole('region', { name: BAZDID.sourceKinds });
		await waitFor(() => expect(chart).toHaveAttribute('aria-busy', 'false'));
		expect(chart).toHaveTextContent('۲۰۰');
		expect(chart).not.toHaveTextContent('۲۵۰');
	});
});

describe('bazdid sources without rows', () => {
	const panel = (name: string) => screen.getByRole('region', { name });

	it('a failed read: both panels say it and offer to try again', async () => {
		vi.mocked(api.sources).mockRejectedValue(new Error('x'));
		render(Sources);
		await waitFor(() => expect(screen.getAllByRole('button', { name: /دوباره/ })).toHaveLength(2));
		expect(panel(BAZDID.sourceKinds)).toContainElement(screen.getAllByRole('alert')[0]);
		expect(panel(BAZDID.sourceHosts)).toContainElement(screen.getAllByRole('alert')[1]);
	});

	it('an empty period: both panels show the title and the words of the document', async () => {
		vi.mocked(api.sources).mockResolvedValue(report<api.SourceRow>([]));
		render(Sources);
		await waitFor(() => expect(screen.getAllByText(BAZDID.emptyTitle)).toHaveLength(2));
		expect(screen.getAllByText(BAZDID.emptyWhy)).toHaveLength(2);
	});
});

describe('bazdid live', () => {
	const LIVE: api.Live = { at: '2026-12-08T05:30:00Z', visitors: 3, pages: [{ path: '/', visitors: 2 }] };
	let state: DocumentVisibilityState = 'visible';

	beforeEach(() => {
		vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
		state = 'visible';
		vi.spyOn(document, 'visibilityState', 'get').mockImplementation(() => state);
	});

	const setVisibility = async (s: DocumentVisibilityState) => {
		state = s;
		await act(() => document.dispatchEvent(new Event('visibilitychange')));
	};

	it('says the first read failed in the panel, with a retry, and draws no number', async () => {
		vi.mocked(api.live).mockReset();
		vi.mocked(api.live).mockRejectedValueOnce(new Error('offline')).mockResolvedValue(LIVE);
		render(Live);
		const retry = await screen.findByRole('button', { name: /دوباره/ });
		expect(screen.queryByRole('article', { name: BAZDID.liveTitle })).toBeNull();
		await fireEvent.click(retry);
		expect(await screen.findByRole('article', { name: BAZDID.liveTitle })).toHaveTextContent('۳');
	});

	it('keeps the number when a later read fails, and recovers with the next good one', async () => {
		vi.mocked(api.live).mockReset();
		vi.mocked(api.live).mockResolvedValueOnce(LIVE).mockRejectedValueOnce(new Error('offline')).mockResolvedValue({ ...LIVE, visitors: 5 });
		render(Live);
		await screen.findByRole('article', { name: BAZDID.liveTitle });
		await act(() => vi.advanceTimersByTimeAsync(15_000));
		expect(screen.getByRole('article', { name: BAZDID.liveTitle })).toHaveTextContent('۳');
		// during the failed repeat the panel shows the error; the words and the dot stay
		expect(await screen.findByRole('button', { name: /دوباره/ })).toBeInTheDocument();
		expect(screen.getByText(BAZDID.liveOn)).toBeInTheDocument();
		expect(document.querySelector('.status .dot')).not.toBeNull();
		expect(document.querySelector('.status')).toHaveAttribute('data-state', 'on');
		await act(() => vi.advanceTimersByTimeAsync(15_000));
		await waitFor(() => expect(screen.getByRole('article', { name: BAZDID.liveTitle })).toHaveTextContent('۵'));
		expect(screen.queryByRole('button', { name: /دوباره/ })).toBeNull();
	});

	it('polls every 15 s while visible, stops while hidden, refreshes on return', async () => {
		vi.mocked(api.live).mockResolvedValue(LIVE);
		render(Live);
		expect(await screen.findByRole('article', { name: BAZDID.liveTitle })).toHaveTextContent('۳');
		expect(api.live).toHaveBeenCalledTimes(1);
		await vi.advanceTimersByTimeAsync(15_000);
		expect(api.live).toHaveBeenCalledTimes(2);
		// the document that says it follows is the one of the page that was just seen to ask twice
		expect(SCREENS['bazdid-live'].follow).toBe(true);

		await setVisibility('hidden');
		expect(screen.getByText(BAZDID.livePaused)).toBeInTheDocument();
		await vi.advanceTimersByTimeAsync(60_000);
		expect(api.live).toHaveBeenCalledTimes(2);

		await setVisibility('visible');
		expect(api.live).toHaveBeenCalledTimes(3);
		await vi.advanceTimersByTimeAsync(15_000);
		expect(api.live).toHaveBeenCalledTimes(4);
	});

	it('says when nobody is here, when the last visit was, and why some visitors never appear', async () => {
		vi.mocked(api.live).mockResolvedValue({ ...LIVE, visitors: 0, pages: [], last_seen: '2026-12-08T05:18:00Z' });
		render(Live);
		expect(await screen.findByText(BAZDID.liveNone)).toBeInTheDocument();
		const why = screen.getByText(new RegExp(BAZDID.liveWhy));
		expect(why).toHaveTextContent('آخرین بازدید: ۱۲ دقیقه پیش');
		expect(screen.getByRole('article', { name: BAZDID.liveTitle })).toHaveTextContent('۱۲ دقیقه پیش');
		expect(screen.getByText(BAZDID.liveOn)).toBeInTheDocument();
	});

	it('shows that it is live, and paused while hidden', async () => {
		vi.mocked(api.live).mockResolvedValue(LIVE);
		const { container } = render(Live);
		await screen.findByRole('article', { name: BAZDID.liveTitle });
		expect(container.querySelector('.status')).toHaveAttribute('data-state', 'on');
		expect(screen.getByText(BAZDID.noVisitYet)).toBeInTheDocument();
		await setVisibility('hidden');
		expect(container.querySelector('.status')).toHaveAttribute('data-state', 'off');
		expect(screen.getByText(BAZDID.liveOff)).toBeInTheDocument();
	});

	it('reads elapsed time in plain words', () => {
		const now = '2026-12-08T10:00:00Z';
		expect(ago('2026-12-08T09:59:40Z', now)).toBe(BAZDID.ago.now);
		expect(ago('2026-12-08T09:48:00Z', now)).toBe('۱۲ دقیقه پیش');
		expect(ago('2026-12-08T07:00:00Z', now)).toBe('۳ ساعت پیش');
		expect(ago('2026-12-05T10:00:00Z', now)).toBe('۳ روز پیش');
		expect(ago(null, now)).toBe('');
	});

	it('waits the same interval after a failure, never less', async () => {
		vi.mocked(api.live).mockReset();
		vi.mocked(api.live).mockRejectedValue(new Error('offline'));
		render(Live);
		await vi.advanceTimersByTimeAsync(14_999);
		expect(api.live).toHaveBeenCalledTimes(1);
		await vi.advanceTimersByTimeAsync(1);
		expect(api.live).toHaveBeenCalledTimes(2);
	});

	it('does not ask under an open confirmation on returning to the tab either', async () => {
		vi.mocked(api.live).mockReset();
		vi.mocked(api.live).mockResolvedValue(LIVE);
		render(Live);
		await screen.findByRole('article', { name: BAZDID.liveTitle });
		const dialog = document.body.appendChild(document.createElement('div'));
		dialog.setAttribute('role', 'alertdialog');
		const see = (state: string) => {
			Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => state });
			document.dispatchEvent(new Event('visibilitychange'));
		};
		await act(() => see('hidden'));
		await act(() => see('visible'));
		expect(api.live).toHaveBeenCalledTimes(1);
		dialog.remove();
		Reflect.deleteProperty(document, 'visibilityState');
	});

	it('does not change under an open confirmation', async () => {
		vi.mocked(api.live).mockReset();
		vi.mocked(api.live).mockResolvedValue(LIVE);
		render(Live);
		const dialog = document.body.appendChild(document.createElement('div'));
		dialog.setAttribute('role', 'alertdialog');
		await vi.advanceTimersByTimeAsync(45_000);
		expect(api.live).toHaveBeenCalledTimes(1);
		dialog.remove();
		await vi.advanceTimersByTimeAsync(15_000);
		expect(api.live).toHaveBeenCalledTimes(2);
	});
});
