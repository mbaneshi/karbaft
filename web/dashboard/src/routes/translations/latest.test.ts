import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/settings', () => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn() }));
vi.mock('$lib/api/translations', async (original) => ({ ...(await original<object>()), translationView: vi.fn(), setTranslation: vi.fn() }));

import { listEntities } from '$lib/api/entities';
import { getSettings } from '$lib/api/settings';
import { setTranslation, translationView } from '$lib/api/translations';
import { toasts } from '$lib/components';
import { TRANSLATIONS as T } from '$lib/messages/translations';
import Page from './+page.svelte';

/** Two pages; every read and every save waits until the test answers it, in any order. */
let reads: { id: string; lang: string; answer: (v: unknown) => void; fail: (e: unknown) => void }[];
let saves: { input: Record<string, unknown>; answer: () => void; fail: (e: unknown) => void }[];
const viewOf = (id: string, lang: string) => ({ published: id === 'A', fields: [{ path: 'title', base: `اصل ${id}`, text: `${id}-${lang}`, state: 'done' }] });
const settled = () => new Promise((done) => setTimeout(done, 5));
const waiting = (id: string, lang = 'ar') => waitFor(() => {
	const q = reads.find((x) => x.id === id && x.lang === lang);
	expect(q, `read ${id} ${lang}`).toBeTruthy();
	return q!;
});
async function answer(id: string, lang = 'ar') {
	const q = await waiting(id, lang);
	reads.splice(reads.indexOf(q), 1);
	q.answer(viewOf(id, lang));
	await settled();
}
const choose = async (id: string) => fireEvent.click(await screen.findByRole('button', { name: T.page(id) }));
const box = () => screen.getByRole<HTMLTextAreaElement>('textbox');

beforeEach(async () => {
	reads = [];
	saves = [];
	toasts.items.length = 0;
	vi.mocked(getSettings).mockImplementation((async () => ({ value: { enabled: ['ar', 'en'] } })) as never);
	vi.mocked(listEntities).mockImplementation((async (type: string) => ({ items: type === 'page' ? ['A', 'B'].map((id) => ({ id, data: { title: id } })) : [] })) as never);
	vi.mocked(translationView).mockImplementation(((lang: string, _type: string, id: string) => new Promise((ok, fail) => reads.push({ id, lang, answer: ok, fail }))) as never);
	vi.mocked(setTranslation).mockImplementation(((input: Record<string, unknown>) => new Promise<void>((ok, fail) => saves.push({ input, answer: ok, fail }))) as never);
	render(Page);
	await choose('A');
	await waiting('A');
});

describe('only the latest read may write, and a save goes to what was loaded', () => {
	it("a slow answer for A after B was chosen: B's words stand", async () => {
		await choose('B');
		await answer('B');
		await answer('A');
		expect(box()).toHaveValue('B-ar');
		expect(screen.queryAllByText('اصل A')).toEqual([]);
	});

	it("a slow answer for one language after the other was chosen", async () => {
		await fireEvent.click(screen.getByRole('tab', { name: 'English' }));
		await answer('A', 'en');
		await answer('A', 'ar');
		expect(box()).toHaveValue('A-en');
	});

	it('a late failure of what was left says nothing', async () => {
		const late = await waiting('A');
		await choose('B');
		await answer('B');
		late.fail(new TypeError('Failed to fetch'));
		await settled();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(box()).toHaveValue('B-ar');
	});

	it('the save names the page and the language that were loaded', async () => {
		await choose('B');
		await answer('B');
		await answer('A');
		await fireEvent.input(box(), { target: { value: 'تازه' } });
		await fireEvent.click(screen.getByRole('button', { name: T.save }));
		expect(saves[0].input).toMatchObject({ target_type: 'page', target_id: 'B', lang: 'ar', published: false });
		expect(JSON.stringify(saves[0].input.fields)).toContain('تازه');
	});

	it('saved with nothing else chosen: it is said, and stays to be read', async () => {
		await answer('A');
		await fireEvent.click(screen.getByRole('button', { name: T.save }));
		saves[0].answer();
		await settled();
		await answer('A');
		expect(screen.getByRole('status')).toHaveTextContent(T.saved);
		expect(toasts.items).toEqual([]);
	});

	it("A is saved while B is opened: B stays as it is, and it is said that A was saved", async () => {
		await answer('A');
		await fireEvent.input(box(), { target: { value: 'تازه' } });
		await fireEvent.click(screen.getByRole('button', { name: T.save }));
		await choose('B');
		await answer('B');
		await fireEvent.input(box(), { target: { value: 'نیمه‌کاره' } });
		saves[0].answer();
		await settled();
		expect(saves[0].input).toMatchObject({ target_id: 'A' });
		expect(box()).toHaveValue('نیمه‌کاره');
		expect(screen.queryByText(T.saved)).toBeNull();
		expect(toasts.items.map((t) => [t.text, t.tone])).toEqual([[`${T.page('A')}: ${T.saved}`, 'success']]);
	});

	it("A could not be saved while B is open: said with A's name, not on B", async () => {
		await answer('A');
		await fireEvent.click(screen.getByRole('button', { name: T.save }));
		await choose('B');
		await answer('B');
		saves[0].fail(new TypeError('Failed to fetch'));
		await settled();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(toasts.items).toHaveLength(1);
		expect(toasts.items[0]).toMatchObject({ tone: 'danger' });
		expect(toasts.items[0].text).toContain(T.page('A'));
	});
});
