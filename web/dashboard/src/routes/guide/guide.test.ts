import { render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const params = vi.hoisted(() => ({ id: 'website' }));
vi.mock('$app/state', () => ({ page: { params } }));
const on = vi.hoisted(() => ({ rent: true }));
vi.mock('$lib/api/modules', () => ({
	modules: vi.fn(async () => (on.rent ? [{ id: 'charges', enabled: true, entities: [{ type: 'charges_building' }] }] : []))
}));

import { LESSONS, lessonById } from '$lib/lessons';
import { session } from '$lib/session.svelte';
import { UI } from '$lib/messages/ui';
import { GUIDE } from '$lib/messages/guide';
import Blocks from '$lib/widgets/Blocks.svelte';
import LessonHint from '$lib/widgets/LessonHint.svelte';
import Index from './+page.svelte';
import One from './[id]/+page.svelte';

beforeEach(() => {
	params.id = 'website';
	session.currency = 'IRR';
});

describe.each([
	['the page', false],
	['its document', true]
])('the guide’s index: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem('karb.screens.tree', '1') : localStorage.removeItem('karb.screens.tree')));
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has exactly one main heading', async () => {
		on.rent = true;
		render(Index);
		await screen.findByRole('link', { name: lessonById('rent')!.title });
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

	it('the guide lists every lesson with a link to it', async () => {
		on.rent = true;
		render(Index);
		await screen.findByRole('link', { name: lessonById('rent')!.title });
		for (const l of LESSONS) {
			const a = screen.getByRole('link', { name: l.title });
			expect(a.getAttribute('href')).toMatch(new RegExp(`/guide/${l.id}$`));
		}
		expect(screen.getByText(GUIDE.description)).toBeInTheDocument();
		// A head with no action draws no actions row: on a phone an empty one adds a gap.
		expect(document.querySelector('.page-header .actions')).toBeNull();
	});

	it('the rent lesson waits for its module', async () => {
		on.rent = false;
		render(Index);
		await new Promise((r) => setTimeout(r));
		expect(screen.queryByRole('link', { name: lessonById('rent')!.title })).toBeNull();
		expect(screen.getByRole('link', { name: LESSONS[0].title })).toBeInTheDocument();
	});

	it('the rent lesson is hidden where the currency is not rial, or not known yet', async () => {
		on.rent = true;
		for (const currency of ['EUR', '']) {
			session.currency = currency;
			const { unmount } = render(Index);
			await new Promise((r) => setTimeout(r));
			expect(screen.queryByRole('link', { name: lessonById('rent')!.title }), currency).toBeNull();
			expect(screen.getByRole('link', { name: LESSONS[0].title })).toBeInTheDocument();
			unmount();
		}
	});
});

describe('guide', () => {
	it('the rent lesson opened by address is not found where the currency is not rial', () => {
		params.id = 'rent';
		session.currency = 'EUR';
		render(One);
		expect(screen.queryByRole('heading', { level: 1, name: lessonById('rent')!.title })).toBeNull();
		expect(screen.getByRole('link', { name: GUIDE.back })).toBeInTheDocument();
	});

	it('a known lesson shows its title', () => {
		render(One);
		expect(screen.getByRole('heading', { level: 1, name: lessonById('website')!.title })).toBeInTheDocument();
	});

	it('an unknown lesson says so and links back', () => {
		params.id = 'xyz';
		render(One);
		expect(screen.getByText('این درس پیدا نشد')).toBeInTheDocument();
		expect(screen.getByRole('link', { name: GUIDE.back }).getAttribute('href')).toMatch(/\/guide$/);
	});

	it('the page-editor lessons exist with Persian text (#457)', () => {
		const ids = ['ladder', 'bands', 'blocks', 'history', 'moduleBlocks'] as const;
		for (const id of ids) {
			const l = lessonById(id);
			expect(l, id).toBeDefined();
			for (const t of [l!.title, l!.short, l!.answer, l!.comparison, ...l!.steps]) {
				expect(t.trim(), id).not.toBe('');
				expect(t, id).toMatch(/[\u0600-\u06FF]/);
			}
			expect(LESSONS.filter((x) => x.id === id)).toHaveLength(1);
		}
	});

	it('the band lesson names the five backgrounds the editor shows', () => {
		const text = JSON.stringify(lessonById('bands'));
		for (const w of [UI.bandNone, UI.bandLight, UI.bandMuted, UI.bandBrand, UI.bandInverse]) expect(text).toContain(w);
	});

	it('the block lesson names the editor groups and blocks, and the page editor links to the lessons', () => {
		const text = JSON.stringify(lessonById('blocks'));
		for (const w of ['معرفی', 'محتوا', 'تصویر', 'اعتماد', 'تماس و اقدام', 'بنر بالای صفحه', 'کارت‌ها', 'گالری', 'خدمات و تعرفه‌ها', 'کارکنان', 'نظر مراجعان', 'پرسش‌های متداول', 'ساعت کاری', 'نشانی و تماس', 'دکمه‌های اقدام', 'قبل و بعد', 'آخرین نوشته‌ها', 'فرم', 'نوبت آنلاین', 'سربرگ سایت', 'پانویس سایت']) expect(text).toContain(w);
		const { container } = render(Blocks, { id: 'doc', label: 'محتوا', field: { 'x-widget': 'blocks' } as never, value: { sections: [{ blocks: [] }] } });
		const hrefs = [...container.querySelectorAll('a')].map((a) => a.getAttribute('href') ?? '');
		for (const id of ['ladder', 'bands', 'blocks']) expect(hrefs.some((h) => h.endsWith(`/guide/${id}`)), id).toBe(true);
		for (const h of hrefs) expect(lessonById(h.split('/guide/')[1]), h).toBeDefined();
	});

	it('a hint for an unknown lesson draws nothing', () => {
		const { container } = render(LessonHint, { id: 'nope' as never });
		expect(container.querySelector('a')).toBeNull();
	});
});
