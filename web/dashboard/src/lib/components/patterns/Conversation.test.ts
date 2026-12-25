import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/agent', async (orig) => ({ ...(await orig<typeof import('$lib/api/agent')>()), chat: vi.fn(), conversation: vi.fn() }));
// A view under an answer reads through `apiReads`: here it answers from memory, so nothing is fetched.
const reads = vi.hoisted(() => ({ item: vi.fn(), records: vi.fn(), items: vi.fn() }));
vi.mock('$lib/view/apiReads', () => ({ apiReads: () => reads }));

vi.mock('$lib/api/settings', () => ({ getSettings: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
vi.mock('$lib/api/storage', async (orig) => ({ ...(await orig<typeof import('$lib/api/storage')>()), uploadFile: vi.fn() }));

import * as api from '$lib/api/agent';
import { getSettings } from '$lib/api/settings';
import { siteInfo } from '$lib/api/site';
import { uploadFile } from '$lib/api/storage';
import { Problem } from '$lib/api';
import type { ViewNode } from '$lib/api/views';
import { AGENT, attachLimit, attachedName, documentTooLarge, readPages, viewNth } from '$lib/messages/agent';
import { KIT } from '$lib/messages/kit';
import { problemMessage } from '$lib/messages';
import { settle } from '$lib/testing/drawing';
import { VIEWS } from '$lib/view/registry';
import Conversation from './Conversation.svelte';
import { entry } from './Conversation.catalog';

/** A reply's view: one card over the visit overview. */
const view = (id: string, label = 'بازدیدکنندگان'): ViewNode => ({
	id: '',
	type: 'view',
	children: [{ id, type: 'stat-card', props: { label, value: '{{item.visitors}}' }, bind: { from: 'bazdid.overview' } }]
});

beforeEach(() => {
	vi.resetAllMocks();
	sessionStorage.clear();
	reads.item.mockResolvedValue({ visitors: 7 });
	vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false });
	vi.mocked(getSettings).mockResolvedValue({ value: { mode: 'online', pictures: false }, version: 0 });
});

async function say(text: string) {
	const box = screen.getByRole('textbox', { name: 'پیام شما' });
	await fireEvent.input(box, { target: { value: text } });
	await fireEvent.keyDown(box, { key: 'Enter' });
}

describe('conversation pattern', () => {
	it('sends the context with each turn and hands a proposal to the screen', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پیشنهاد دادم.', changeset_id: 'cs1' });
		const onproposal = vi.fn();
		render(Conversation, { props: { idPrefix: 't', context: { type: 'page', id: 'p1' }, onproposal } });
		await say('تیتر را عوض کن');
		await waitFor(() => expect(onproposal).toHaveBeenCalledWith('cs1'));
		expect(api.chat).toHaveBeenCalledWith('تیتر را عوض کن', null, { type: 'page', id: 'p1' });
		expect(screen.getByText('پیشنهاد دادم.')).toBeInTheDocument();
		// No storage key: nothing is remembered.
		expect(sessionStorage.length).toBe(0);
	});

	it('shows the Persian message for a refused turn and keeps what was written', async () => {
		vi.mocked(api.chat).mockRejectedValue(new Problem({ status: 503, title: 'x', detail: 'x', code: 'agent.unavailable' }));
		render(Conversation, { idPrefix: 't' });
		await say('سلام');
		const msg = entry.operations!.errors.find((e) => e.code === 'agent.unavailable')!.message;
		expect(await screen.findByText(msg)).toBeInTheDocument();
		expect((screen.getByRole('textbox', { name: 'پیام شما' }) as HTMLTextAreaElement).value).toBe('سلام');
	});

	const failing = () => Promise.reject(new Problem({ status: 503, title: 'x', detail: 'x', code: 'agent.unavailable' }));
	const box = () => screen.getByRole('textbox', { name: 'پیام شما' }) as HTMLTextAreaElement;

	it('a failed message comes back to the box and is not shown as sent', async () => {
		vi.mocked(api.chat).mockImplementation(failing);
		const { container } = render(Conversation, { idPrefix: 't' });
		await say('سلام');
		await waitFor(() => expect(box().value).toBe('سلام'));
		expect(container.querySelector('li.user')).toBeNull();
	});

	it('the box stays usable while a turn runs, and a second Enter keeps the text', async () => {
		let fail!: (e: unknown) => void;
		vi.mocked(api.chat).mockImplementation(() => new Promise((_, no) => (fail = no)));
		render(Conversation, { idPrefix: 't' });
		await say('یک');
		expect(box()).toBeEnabled();
		await say('دو');
		expect(api.chat).toHaveBeenCalledTimes(1);
		expect(box().value).toBe('دو');
		// What failed goes back above what was written meanwhile: nothing is lost.
		fail(new Error('offline'));
		await waitFor(() => expect(box().value).toBe('یک\nدو'));
	});

	it('counts the seconds beside the status line, outside what is read aloud', async () => {
		vi.useFakeTimers();
		try {
			vi.mocked(api.chat).mockImplementation(() => new Promise(() => {}));
			const { container } = render(Conversation, { idPrefix: 't' });
			await say('یک');
			await vi.advanceTimersByTimeAsync(12_000);
			expect(screen.getByRole('status').textContent).toBe(AGENT.thinking);
			expect(container.querySelector('.seconds')).toHaveTextContent(`۱۲ ${AGENT.secondsUnit}`);
			expect(container.querySelector('.seconds')).toHaveAttribute('aria-hidden', 'true');
		} finally {
			vi.useRealTimers();
		}
	});

	it('on a touch screen Enter makes a new line and the button sends', async () => {
		window.matchMedia = vi.fn().mockReturnValue({ matches: true }) as unknown as typeof window.matchMedia;
		try {
			vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'باشه.', changeset_id: null });
			render(Conversation, { idPrefix: 't' });
			await say('یک');
			expect(api.chat).not.toHaveBeenCalled();
			expect(screen.getByText(AGENT.messageHintTouch)).toBeInTheDocument();
			await fireEvent.click(screen.getByRole('button', { name: AGENT.send }));
			await waitFor(() => expect(api.chat).toHaveBeenCalledWith('یک', null, null));
		} finally {
			// @ts-expect-error jsdom has none of its own
			delete window.matchMedia;
		}
	});

	it('the line sticks to the bottom only once there is a message, so it never covers the examples', () => {
		const empty = render(Conversation, { idPrefix: 't' });
		expect(empty.container.querySelector('form.stuck')).toBeNull();
		const talking = render(Conversation, { idPrefix: 'u', initial: [{ role: 'user', content: 'الف' }] });
		expect(talking.container.querySelector('form.stuck')).not.toBeNull();
	});

	it('keeps the caret in the box after the button sends', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'باشه.', changeset_id: null });
		render(Conversation, { idPrefix: 't' });
		await fireEvent.input(box(), { target: { value: 'یک' } });
		await fireEvent.click(screen.getByRole('button', { name: AGENT.send }));
		expect(document.activeElement).toBe(box());
	});

	it('offers no document while the site does not take them', async () => {
		render(Conversation, { idPrefix: 't' });
		await settle();
		expect(screen.queryByRole('button', { name: AGENT.attach })).toBeNull();
	});

	async function attach() {
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false, documents: true });
		vi.mocked(uploadFile).mockResolvedValue({ id: 'f1' } as Awaited<ReturnType<typeof uploadFile>>);
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('button', { name: AGENT.attach });
		const input = container.querySelector('input[type="file"]')!;
		await fireEvent.change(input, { target: { files: [new File(['x'], 'offer.pdf', { type: 'application/pdf' })] } });
		await screen.findByRole('button', { name: `${AGENT.detach}: offer.pdf` });
	}

	it('sends an attached document by its file id and says which pages were read', async () => {
		vi.mocked(api.chat).mockResolvedValue({
			conversation_id: 'k1',
			reply: 'خواندم.',
			changeset_id: null,
			document: { truncated: true, chars: 30000, pages_read: 12, pages_total: 80, notes: [{ kind: 'picture_pages', count: 3 }] }
		});
		await attach();
		// Uploaded as a file of this person's chat.
		expect(uploadFile).toHaveBeenCalledWith(expect.any(File), undefined, undefined, 'file', true);
		await say('خلاصه کن');
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('خلاصه کن', null, null, { document: 'f1' }));
		expect(await screen.findByText(`${readPages(12, 80)} ۳ صفحه عکس بود و خوانده نشد.`)).toBeInTheDocument();
		expect(screen.getByText(attachedName('offer.pdf'))).toBeInTheDocument();
		// One message only carries it.
		expect(screen.queryByRole('button', { name: `${AGENT.detach}: offer.pdf` })).toBeNull();
	});

	it('keeps an attached picture with this chat’s files', async () => {
		vi.mocked(getSettings).mockResolvedValue({ value: { pictures: true, mode: 'online' }, version: 1 } as Awaited<ReturnType<typeof getSettings>>);
		vi.mocked(uploadFile).mockResolvedValue({ id: 'p1' } as Awaited<ReturnType<typeof uploadFile>>);
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByText(AGENT.pictureNotice);
		const input = container.querySelector('input[type="file"]')!;
		await fireEvent.change(input, { target: { files: [new File(['x'], 'a.png', { type: 'image/png' })] } });
		await waitFor(() => expect(uploadFile).toHaveBeenCalledWith(expect.any(File), undefined, undefined, 'file', true));
	});

	it.each([
		[4 * 1048576, () => attachLimit(4 * 1048576)],
		[0, () => AGENT.attachNoRoom]
	])('says before a file is chosen what size is read now (%i)', async (document_max_bytes, said) => {
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false, documents: true, document_max_bytes });
		render(Conversation, { idPrefix: 't' });
		expect(await screen.findByText(said())).toBeInTheDocument();
	});

	it('checks a chosen file against the limit as it stands then', async () => {
		const info = { site_name: 's', operator_name: 'o', bale_bot: false, documents: true };
		vi.mocked(siteInfo)
			.mockResolvedValueOnce({ ...info, document_max_bytes: 4 * 1048576 })
			.mockResolvedValue({ ...info, document_max_bytes: 0 });
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('button', { name: AGENT.attach });
		await fireEvent.change(container.querySelector('input[type="file"]')!, { target: { files: [new File(['x'], 'a.pdf')] } });
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent(AGENT.attachNoRoom));
		expect(uploadFile).not.toHaveBeenCalled();
	});

	it('does not upload a file over what can be read now, and says the size', async () => {
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false, documents: true, document_max_bytes: 4 * 1048576 });
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('button', { name: AGENT.attach });
		const big = new File(['x'], 'big.pdf', { type: 'application/pdf' });
		Object.defineProperty(big, 'size', { value: 4 * 1048576 + 1 });
		await fireEvent.change(container.querySelector('input[type="file"]')!, { target: { files: [big] } });
		expect(await screen.findByText(documentTooLarge(4 * 1048576))).toBeInTheDocument();
		expect(uploadFile).not.toHaveBeenCalled();
	});

	it('keeps the document when the turn is refused', async () => {
		vi.mocked(api.chat).mockRejectedValue(new Problem({ status: 422, title: 'x', detail: 'x', code: 'document.protected' }));
		await attach();
		await say('خلاصه کن');
		expect(await screen.findByText(entry.operations!.errors.find((e) => e.code === 'document.protected')!.message)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: `${AGENT.detach}: offer.pdf` })).toBeInTheDocument();
	});

	it('offers no picture while the site does not read them', async () => {
		render(Conversation, { idPrefix: 't' });
		await settle();
		expect(screen.queryByRole('group', { name: AGENT.attachPicture })).toBeNull();
	});

	it('sends an attached picture by its file id', async () => {
		vi.mocked(getSettings).mockResolvedValue({ value: { mode: 'online', pictures: true }, version: 1 });
		vi.mocked(uploadFile).mockResolvedValue({ id: 'f1' } as Awaited<ReturnType<typeof uploadFile>>);
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'خواندم.', changeset_id: null });
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('group', { name: AGENT.attachPicture });
		const input = container.querySelector('input[type="file"]')!;
		await fireEvent.change(input, { target: { files: [new File(['x'], 'menu.jpg', { type: 'image/jpeg' })] } });
		await screen.findByText('menu.jpg', { selector: 'li bdi' });
		await say('این فهرست را بخوان');
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('این فهرست را بخوان', null, null, { attachments: ['f1'] }));
		expect(await screen.findByText(AGENT.pictureAttached)).toBeInTheDocument();
	});

	it('names no file beside the button once no picture is attached', async () => {
		vi.mocked(getSettings).mockResolvedValue({ value: { mode: 'online', pictures: true }, version: 1 });
		vi.mocked(uploadFile).mockResolvedValue({ id: 'f1' } as Awaited<ReturnType<typeof uploadFile>>);
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'خواندم.', changeset_id: null });
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('group', { name: AGENT.attachPicture });
		const input = container.querySelector('input[type="file"]')!;
		const beside = () => container.querySelector('#t-picture-name')!.textContent?.trim();
		const pick = async () => {
			await fireEvent.change(input, { target: { files: [new File(['x'], 'menu.jpg', { type: 'image/jpeg' })] } });
			await screen.findByText('menu.jpg', { selector: 'li bdi' });
		};
		await pick();
		expect(beside()).toBe('menu.jpg');
		await fireEvent.click(screen.getByRole('button', { name: `${AGENT.detachPicture}: menu.jpg` }));
		await waitFor(() => expect(beside()).toBe(KIT.noFile));
		await pick();
		await say('این را بخوان');
		await screen.findByText('خواندم.');
		expect(beside()).toBe(KIT.noFile);
	});

	it('sends a picture and a document with one message', async () => {
		vi.mocked(getSettings).mockResolvedValue({ value: { mode: 'online', pictures: true }, version: 1 });
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false, documents: true });
		vi.mocked(uploadFile)
			.mockResolvedValueOnce({ id: 'd1' } as Awaited<ReturnType<typeof uploadFile>>)
			.mockResolvedValueOnce({ id: 'p1' } as Awaited<ReturnType<typeof uploadFile>>);
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'خواندم.', changeset_id: null });
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('button', { name: AGENT.attach });
		await screen.findByRole('group', { name: AGENT.attachPicture });
		const [documentInput, pictureInput] = ['input[type="file"][accept^=".pdf"]', 'input[type="file"][accept^="image/"]'].map((s) => container.querySelector(s)!);
		await fireEvent.change(documentInput, { target: { files: [new File(['x'], 'offer.pdf', { type: 'application/pdf' })] } });
		await screen.findByRole('button', { name: `${AGENT.detach}: offer.pdf` });
		await fireEvent.change(pictureInput, { target: { files: [new File(['x'], 'menu.jpg', { type: 'image/jpeg' })] } });
		await screen.findByText('menu.jpg', { selector: 'li bdi' });
		await say('هر دو را بخوان');
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('هر دو را بخوان', null, null, { attachments: ['p1'], document: 'd1' }));
	});

	it('the panel variant scrolls its messages inside the panel', () => {
		const { container } = render(Conversation, { idPrefix: 't', variant: 'panel', initial: [{ role: 'user', content: 'الف' }] });
		expect(container.querySelector('section.conversation.panel')).toBeTruthy();
	});

	it('lists a Persian message for every error code it can show', () => {
		for (const e of entry.operations!.errors) expect(e.message, e.code).toMatch(/[؀-ۿ]/);
	});

	it('with views on, a turn asks for a view and draws it under the answer', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'نمای بازدید را گذاشتم.', changeset_id: null, view: view('a') });
		render(Conversation, { props: { idPrefix: 't', views: true } });
		await say('بازدید این ماه چطور بود؟');
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('بازدید این ماه چطور بود؟', null, null, { views: true }));
		// The text is there, and under it, in the same message, the view.
		const bubble = await screen.findByText('نمای بازدید را گذاشتم.');
		await settle();
		const frame = screen.getByRole('region', { name: AGENT.viewLabel });
		expect(bubble.closest('li')).toBe(frame.closest('li'));
		expect(bubble.compareDocumentPosition(frame) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(screen.getByRole('article', { name: 'بازدیدکنندگان' })).toHaveTextContent('۷');
		expect(reads.item).toHaveBeenCalledTimes(1);
		// The next turn of the conversation asks for views too.
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'باشه.', changeset_id: null, view: null });
		await say('ممنون');
		await waitFor(() => expect(api.chat).toHaveBeenLastCalledWith('ممنون', 'k1', null, { views: true }));
		await screen.findByText('باشه.');
		expect(screen.getAllByRole('region', { name: AGENT.viewLabel })).toHaveLength(1);
	});

	it('without views a turn asks for none and draws none', async () => {
		// A reply that carries a view all the same (it should not): the text alone is drawn.
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پاسخ.', changeset_id: null, view: view('a') });
		render(Conversation, { props: { idPrefix: 't' } });
		await say('سلام');
		await screen.findByText('پاسخ.');
		await settle();
		expect(api.chat).toHaveBeenCalledWith('سلام', null, null);
		expect(screen.queryByRole('region', { name: AGENT.viewLabel })).toBeNull();
		expect(screen.queryByRole('article')).toBeNull();
		expect(reads.item).not.toHaveBeenCalled();
		// A stored conversation with a view: the same.
		vi.mocked(api.conversation).mockResolvedValue({ messages: [{ role: 'assistant', content: 'قدیمی', view: view('b') }] });
		sessionStorage.setItem('kept', 'k9');
		render(Conversation, { props: { idPrefix: 'u', storageKey: 'kept' } });
		await screen.findByText('قدیمی');
		await settle();
		expect(screen.queryByRole('article')).toBeNull();
		expect(reads.item).not.toHaveBeenCalled();
	});

	it('a restored conversation draws its newest view and offers the older ones', async () => {
		vi.mocked(api.conversation).mockResolvedValue({
			messages: [
				{ role: 'user', content: 'یک' },
				{ role: 'assistant', content: 'پاسخ یک', view: view('a', 'کارت یک') },
				{ role: 'user', content: 'دو' },
				{ role: 'assistant', content: 'پاسخ دو', view: view('b', 'کارت دو') },
				{ role: 'assistant', content: 'بدون نما' },
				{ role: 'assistant', content: 'پاسخ سه', view: view('c', 'کارت سه') }
			]
		});
		sessionStorage.setItem('kept', 'k9');
		render(Conversation, { props: { idPrefix: 't', storageKey: 'kept', views: true } });
		await screen.findByText('پاسخ سه');
		await settle();
		// Only the newest reads and draws; each older one waits for its button.
		expect(screen.getAllByRole('article').map((c) => c.getAttribute('aria-label'))).toEqual(['کارت سه']);
		expect(screen.getAllByRole('button', { name: AGENT.viewShow })).toHaveLength(2);
		expect(reads.item).toHaveBeenCalledTimes(1);
		// Every view is a region with a name of its own.
		const names = screen.getAllByRole('region').map((r) => r.getAttribute('aria-label')).filter((n) => n?.startsWith(AGENT.viewLabel));
		expect(names).toEqual([AGENT.viewLabel, viewNth(2), viewNth(3)]);
		expect(new Set(names).size).toBe(3);

		// Opening an older one reads then, and it stays drawn.
		await fireEvent.click(screen.getAllByRole('button', { name: AGENT.viewShow })[0]);
		await settle();
		expect(reads.item).toHaveBeenCalledTimes(2);
		expect(screen.getAllByRole('article').map((c) => c.getAttribute('aria-label'))).toEqual(['کارت یک', 'کارت سه']);
		// A new answer with a view draws by itself; the views drawn before stay as they are.
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k9', reply: 'پاسخ چهار', changeset_id: null, view: view('d', 'کارت چهار') });
		await say('چهار');
		await screen.findByText('پاسخ چهار');
		await settle();
		expect(screen.getAllByRole('article').map((c) => c.getAttribute('aria-label'))).toEqual(['کارت یک', 'کارت سه', 'کارت چهار']);
		expect(screen.getAllByRole('button', { name: AGENT.viewShow })).toHaveLength(1);
	});

	it('a view that cannot be drawn leaves the messages as they are', async () => {
		const Throws = (() => {
			throw new Error('a renderer broke');
		}) as unknown as (typeof VIEWS)[string]['component'];
		VIEWS['test-throws'] = { component: Throws, takes: 'none', adapt: () => ({}) };
		const quiet = vi.spyOn(console, 'error').mockImplementation(() => {});
		try {
			const broken: ViewNode = { id: '', type: 'view', children: [{ id: 'x', type: 'test-throws' }] };
			vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پاسخ با نمای خراب', changeset_id: null, view: broken });
			render(Conversation, { props: { idPrefix: 't', views: true } });
			await say('پرسش');
			await screen.findByText('پاسخ با نمای خراب');
			await settle();
			expect(screen.getByText(AGENT.viewFailed)).toBeInTheDocument();
			// The question, the answer's text and the message box are all still there.
			expect(screen.getByText('پرسش')).toBeInTheDocument();
			expect(screen.getByText('پاسخ با نمای خراب')).toBeInTheDocument();
			expect(screen.getByRole('textbox', { name: 'پیام شما' })).toBeEnabled();
		} finally {
			delete VIEWS['test-throws'];
			quiet.mockRestore();
		}
	});

	it('keeps the pictures of a refused turn, but not one the model cannot read', async () => {
		vi.mocked(getSettings).mockResolvedValue({ value: { mode: 'online', pictures: true }, version: 1 });
		vi.mocked(uploadFile).mockResolvedValue({ id: 'f1' } as Awaited<ReturnType<typeof uploadFile>>);
		vi.mocked(api.chat)
			.mockRejectedValueOnce(new Problem({ status: 503, title: 'x', detail: 'x', code: 'agent.unavailable' }))
			.mockRejectedValueOnce(new Problem({ status: 422, title: 'x', detail: 'x', code: 'ai.picture_unreadable' }));
		const { container } = render(Conversation, { idPrefix: 't' });
		await screen.findByRole('group', { name: AGENT.attachPicture });
		const input = container.querySelector('input[type="file"]')!;
		await fireEvent.change(input, { target: { files: [new File(['x'], 'menu.jpg', { type: 'image/jpeg' })] } });
		await screen.findByText('menu.jpg', { selector: 'li bdi' });
		await say('این را بخوان');
		await screen.findByText(problemMessage(new Problem({ status: 503, title: 'x', detail: 'x', code: 'agent.unavailable' })));
		expect(screen.getByText('menu.jpg', { selector: 'li bdi' })).toBeInTheDocument();
		await say('این را بخوان');
		await screen.findByText(problemMessage(new Problem({ status: 422, title: 'x', detail: 'x', code: 'ai.picture_unreadable' })));
		expect(screen.queryByText('menu.jpg', { selector: 'li bdi' })).toBeNull();
	});
});
