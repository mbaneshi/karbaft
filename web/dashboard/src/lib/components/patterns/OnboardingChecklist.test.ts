import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { OnboardingStep, StepKey } from '$lib/api/onboarding';
import { ONBOARDING as T } from '$lib/messages/onboarding';
import OnboardingChecklist from './OnboardingChecklist.svelte';
import { CHEERED_KEY, LATER_KEY, SKIPPED_KEY } from './onboardingStore';

const HREFS: Record<StepKey, string> = {
	name: '/settings/site',
	contact: '/e/page/p1',
	logo: '/settings/site',
	privacy: '/e/page/p2',
	bale: '/settings/notify',
	alerts: '/settings/notify',
	permit: '/settings/chrome',
	food_facts: '/e/page',
	craft_facts: '/e/page',
	phone: '/account',
	first_product: '/shop/products/new',
	first_post: '/e/post/new',
	sample_text: '/e/page/p3',
	booking_hours: '/appointments/settings',
	delivery: '/shop/delivery'
};
const ORDER: StepKey[] = ['name', 'contact', 'logo', 'privacy', 'bale', 'first_post'];

/** Six steps; `doneKeys` are done. */
const steps = (doneKeys: StepKey[] = []): OnboardingStep[] =>
	ORDER.map((key) => ({ key, done: doneKeys.includes(key), href: HREFS[key], skippable: key === 'first_post' }));

const doLinks = () => screen.queryAllByRole('link', { name: new RegExp(`^${T.doIt}`) });

beforeEach(() => {
	localStorage.clear();
	sessionStorage.clear();
});
afterEach(() => vi.restoreAllMocks());

describe('onboarding checklist', () => {
	it('marks a pack\'s sample as «نمونه», not done, and keeps it on the owner\'s word (#365)', async () => {
		const list = steps().map((s) => (s.key === 'name' || s.key === 'privacy' ? { ...s, review: true } : s));
		const onconfirm = vi.fn().mockResolvedValue(undefined);
		render(OnboardingChecklist, { steps: list, onconfirm, remember: false });
		expect(screen.getByText('۰ از ۶ انجام شد')).toBeInTheDocument();
		expect(screen.getAllByText(T.sample)).toHaveLength(2);
		expect(screen.getAllByRole('link', { name: new RegExp(`^${T.review}`) })).toHaveLength(2);
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${T.keep}\\s*${T.steps.name}`) }));
		expect(onconfirm).toHaveBeenCalledWith('name');
		// The privacy text asks for a stronger word.
		expect(screen.getByRole('button', { name: new RegExp(`^${T.keepPrivacy}\\s*${T.steps.privacy}`) })).toBeInTheDocument();
	});

	it('lists each place that still holds sample text, a link to its editor', () => {
		const places = [
			{ title: 'تماس با ما', href: '/e/page/p3' },
			{ title: '', href: '/settings/chrome' }
		];
		const list: OnboardingStep[] = [{ key: 'sample_text', done: false, review: true, href: '/e/page/p3', skippable: false, places }];
		render(OnboardingChecklist, { steps: list, onconfirm: vi.fn(), remember: false });
		expect(screen.getByRole('link', { name: 'تماس با ما' })).toHaveAttribute('href', '/admin/e/page/p3');
		expect(screen.getByRole('link', { name: T.settingsPlaces['/settings/chrome'] })).toHaveAttribute('href', '/admin/settings/chrome');
		expect(screen.queryByRole('link', { name: new RegExp(`^${T.review}`) })).toBeNull();
		expect(screen.getByRole('button', { name: new RegExp(`^${T.keep}`) })).toBeInTheDocument();
	});

	it('asks the owner to say the booking hours are right', () => {
		const list: OnboardingStep[] = [{ key: 'booking_hours', done: false, review: true, href: '/appointments/settings', skippable: false }];
		render(OnboardingChecklist, { steps: list, onconfirm: vi.fn(), remember: false });
		expect(screen.getByRole('button', { name: new RegExp(`^${T.keepBooking}`) })).toBeInTheDocument();
	});

	it('says so when keeping a sample fails, and offers no keep without a handler', async () => {
		const list = steps().map((s) => (s.key === 'name' ? { ...s, review: true } : s));
		const { unmount } = render(OnboardingChecklist, { steps: list, onconfirm: vi.fn().mockRejectedValue(new Error('x')), remember: false });
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${T.keep}\\s*${T.steps.name}`) }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent(T.keepFailed));
		unmount();
		render(OnboardingChecklist, { steps: list, remember: false });
		expect(screen.queryByRole('button', { name: new RegExp(`^${T.keep}`) })).toBeNull();
	});

	it('draws six steps and the progress in Persian digits', () => {
		render(OnboardingChecklist, { steps: steps(['name', 'logo']) });
		expect(screen.getAllByRole('listitem')).toHaveLength(6);
		expect(screen.getByText('۲ از ۶ انجام شد')).toBeInTheDocument();
		const links = doLinks();
		expect(links).toHaveLength(4);
		expect(links.map((a) => a.getAttribute('href'))).toEqual(['/admin/e/page/p1', '/admin/e/page/p2', '/admin/settings/notify', '/admin/e/post/new']);
		// Closed steps are said in words too, not by colour alone.
		expect(screen.getAllByText(new RegExp(`^${T.closed}`))).toHaveLength(2);
	});

	it('only a skippable step offers «لازم ندارم», and using it closes the step', async () => {
		render(OnboardingChecklist, { steps: steps(['name']) });
		const skips = screen.getAllByRole('button', { name: new RegExp(T.skip) });
		expect(skips).toHaveLength(1);
		expect(screen.getByText('۱ از ۶ انجام شد')).toBeInTheDocument();
		await fireEvent.click(skips[0]);
		expect(screen.getByText('۲ از ۶ انجام شد')).toBeInTheDocument();
		expect(localStorage.getItem(SKIPPED_KEY)).toBe('["first_post"]');
		expect(screen.queryAllByRole('button', { name: new RegExp(T.skip) })).toHaveLength(0);
		expect(doLinks()).toHaveLength(4);
	});

	it('a remembered skip closes the step on the next visit', () => {
		localStorage.setItem(SKIPPED_KEY, '["first_post"]');
		render(OnboardingChecklist, { steps: steps() });
		expect(screen.getByText('۱ از ۶ انجام شد')).toBeInTheDocument();
		expect(doLinks()).toHaveLength(5);
	});

	it('«بعداً» hides the card for this session', async () => {
		const { container } = render(OnboardingChecklist, { steps: steps() });
		await fireEvent.click(screen.getByRole('button', { name: T.later }));
		expect(container.querySelector('[data-testid="onboarding"]')).toBeNull();
		expect(screen.queryByText(T.title)).toBeNull();
		expect(sessionStorage.getItem(LATER_KEY)).toBe('1');
	});

	it('stays hidden when «بعداً» was already used in this session', () => {
		sessionStorage.setItem(LATER_KEY, '1');
		const { container } = render(OnboardingChecklist, { steps: steps() });
		expect(container.querySelector('[data-testid="onboarding"]')).toBeNull();
	});

	it('finished shows the line once, then nothing', async () => {
		const all = steps(ORDER);
		const first = render(OnboardingChecklist, { steps: all });
		expect(screen.getByText(T.finished)).toBeInTheDocument();
		await waitFor(() => expect(localStorage.getItem(CHEERED_KEY)).toBe('1'));
		first.unmount();
		const second = render(OnboardingChecklist, { steps: all });
		expect(second.container.querySelector('[data-testid="onboarding"]')).toBeNull();
		expect(screen.queryByText(T.finished)).toBeNull();
	});

	it('finishing while hidden still shows the line next time', async () => {
		sessionStorage.setItem(LATER_KEY, '1');
		const hiddenCard = render(OnboardingChecklist, { steps: steps(ORDER) });
		expect(hiddenCard.container.querySelector('[data-testid="onboarding"]')).toBeNull();
		await Promise.resolve();
		expect(localStorage.getItem(CHEERED_KEY)).toBeNull();
		hiddenCard.unmount();
		sessionStorage.clear();
		render(OnboardingChecklist, { steps: steps(ORDER) });
		expect(screen.getByText(T.finished)).toBeInTheDocument();
	});

	it('five steps (a site without its own bot) reach the finished line', () => {
		render(OnboardingChecklist, { steps: steps(ORDER).filter((s) => s.key !== 'bale') });
		expect(screen.getByText(T.finished)).toBeInTheDocument();
	});

	it('a step that reopens brings the card back', async () => {
		localStorage.setItem(CHEERED_KEY, '1');
		render(OnboardingChecklist, { steps: steps(ORDER.filter((k) => k !== 'privacy')) });
		expect(screen.getAllByRole('listitem')).toHaveLength(6);
		expect(screen.getByText('۵ از ۶ انجام شد')).toBeInTheDocument();
		await waitFor(() => expect(localStorage.getItem(CHEERED_KEY)).toBeNull());
	});

	it('remember={false} reads and writes no storage', async () => {
		localStorage.setItem(SKIPPED_KEY, '["first_post"]');
		render(OnboardingChecklist, { steps: steps(), remember: false });
		expect(screen.getByText('۰ از ۶ انجام شد')).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(T.skip) }));
		expect(screen.getByText('۱ از ۶ انجام شد')).toBeInTheDocument();
		expect(localStorage.getItem(SKIPPED_KEY)).toBe('["first_post"]');
		expect(localStorage.getItem(CHEERED_KEY)).toBeNull();
	});

	it('damaged storage means no skips and no error', () => {
		localStorage.setItem(SKIPPED_KEY, 'not json');
		render(OnboardingChecklist, { steps: steps() });
		expect(screen.getAllByRole('listitem')).toHaveLength(6);
		expect(screen.getByText('۰ از ۶ انجام شد')).toBeInTheDocument();
	});

	it('a skip list of the wrong shape is ignored', () => {
		localStorage.setItem(SKIPPED_KEY, '{"first_post":true}');
		render(OnboardingChecklist, { steps: steps() });
		expect(screen.getByText('۰ از ۶ انجام شد')).toBeInTheDocument();
	});

	it('storage that throws on access means no skips and no error', async () => {
		const boom = () => {
			throw new DOMException('denied', 'SecurityError');
		};
		vi.spyOn(Storage.prototype, 'getItem').mockImplementation(boom);
		vi.spyOn(Storage.prototype, 'setItem').mockImplementation(boom);
		vi.spyOn(Storage.prototype, 'removeItem').mockImplementation(boom);
		render(OnboardingChecklist, { steps: steps() });
		expect(screen.getAllByRole('listitem')).toHaveLength(6);
		// Using the buttons does not throw either; the choice holds for this page.
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(T.skip) }));
		expect(screen.getByText('۱ از ۶ انجام شد')).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: T.later }));
		expect(screen.queryByText(T.title)).toBeNull();
	});

	it('the open list links to the guide', () => {
		render(OnboardingChecklist, { steps: steps(['name']) });
		expect(screen.getByRole('link', { name: T.guide })).toHaveAttribute('href', '/admin/guide');
	});

	it('the finished line does not', () => {
		render(OnboardingChecklist, { steps: steps(ORDER) });
		expect(screen.getByTestId('onboarding-finished')).toBeInTheDocument();
		expect(screen.queryByRole('link', { name: T.guide })).toBeNull();
	});
});
