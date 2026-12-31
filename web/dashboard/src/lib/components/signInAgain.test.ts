import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/auth', () => ({
	login: vi.fn(),
	me: vi.fn(),
	requestCode: vi.fn(),
	verifyCode: vi.fn(),
	signInMethods: vi.fn(async () => ({ code: false }))
}));

import { request } from '$lib/api/core';
import { login, me } from '$lib/api/auth';
import { LOGIN } from '$lib/messages/login';
import { OTHER_ACCOUNT, signInAgain } from '$lib/signInAgain.svelte';
import SignInAgain from './SignInAgain.svelte';
import { toasts } from './toast.svelte';

const answer = (status: number) => vi.fn(async () => new Response(status === 204 ? null : '{}', { status }));
const write = (path = '/v1/commands/x') => request('POST', path, {}).catch(() => {});
const window_ = () => screen.queryByRole('dialog');
const onperms = vi.fn();
const show = () => render(SignInAgain, { onperms });

beforeEach(() => {
	vi.clearAllMocks();
	sessionStorage.clear();
	signInAgain.open = false;
	signInAgain.sub = 'u1';
	signInAgain.self = null;
	toasts.items.length = 0;
	vi.stubGlobal('fetch', answer(401));
});

async function signIn() {
	const d = within(await screen.findByRole('dialog'));
	const field = (id: string) => waitFor(() => document.getElementById(`again-${id}`) ?? Promise.reject(new Error(id)));
	await fireEvent.input(await field('username'), { target: { value: 'sara' } });
	await fireEvent.input(await field('password'), { target: { value: 'x' } });
	await fireEvent.click(d.getByRole('button', { name: LOGIN.submit }));
}

describe('signing in again over the page', () => {
	it('opens one window for two writes refused together, saying what to do', async () => {
		show();
		await Promise.all([write(), write()]);
		expect(await screen.findByRole('dialog')).toHaveTextContent(LOGIN.againText);
		expect(screen.getAllByRole('dialog')).toHaveLength(1);
	});

	it.each([
		['a read’s 401', () => request('GET', '/v1/x').catch(() => {})],
		['a question sent as a POST', () => request('POST', '/v1/x', {}, undefined, { read: true }).catch(() => {})],
		['the sign-in routes themselves', () => write('/v1/auth/password')]
	])('stays shut on %s', async (_w, ask) => {
		show();
		await ask();
		await new Promise((r) => setTimeout(r, 20));
		expect(window_()).toBeNull();
	});

	it('closes when the same person signs in, and sends nothing by itself', async () => {
		vi.mocked(me).mockResolvedValue({ sub: 'u1', username: 'sara', perms: [] });
		show();
		await write();
		await signIn();
		await waitFor(() => expect(window_()).toBeNull());
		expect(login).toHaveBeenCalledWith('sara', 'x');
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('loads the page anew for another person', async () => {
		const reload = vi.fn();
		vi.stubGlobal('location', { ...window.location, assign: reload });
		vi.mocked(me).mockResolvedValue({ sub: 'u2', username: 'reza', perms: [] });
		show();
		await write();
		await signIn();
		await waitFor(() => expect(reload).toHaveBeenCalledWith('/admin/'));
		expect(sessionStorage.getItem(OTHER_ACCOUNT)).toBe('1');
		expect(Object.keys(sessionStorage)).toEqual([OTHER_ACCOUNT]);
	});

	it.each([
		['«later»', async () => fireEvent.click(await screen.findByRole('button', { name: LOGIN.later }))],
		['Escape', async () => fireEvent.keyDown(await screen.findByRole('dialog'), { key: 'Escape' })]
	])('after %s only a person opens it again, never a write that runs by itself', async (_w, shut) => {
		show();
		await write();
		await shut();
		await waitFor(() => expect(window_()).toBeNull());
		await write();
		await new Promise((r) => setTimeout(r, 20));
		expect(window_()).toBeNull();
		await fireEvent.click(document.body.appendChild(document.createElement('button')));
		await write();
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
	});

	it('puts the same person’s new rights in place, says to save again and goes back to the button', async () => {
		vi.mocked(me).mockResolvedValue({ sub: 'u1', username: 'sara', perms: ['a:read'] });
		const save = document.body.appendChild(document.createElement('button'));
		show();
		await fireEvent.click(save);
		await write();
		await signIn();
		await waitFor(() => expect(document.activeElement).toBe(save));
		expect(onperms).toHaveBeenCalledWith(['a:read']);
		expect(toasts.items.map((t) => t.text)).toContain(LOGIN.againDone);
		save.remove();
	});

	it('asks who it is when the tab is seen again: another person, with no 401, is sent to the first page', async () => {
		const assign = vi.fn();
		vi.stubGlobal('location', { ...window.location, assign });
		vi.mocked(me).mockResolvedValue({ sub: 'u2', username: 'reza', perms: [] });
		show();
		await fireEvent(window, new Event('focus'));
		await waitFor(() => expect(assign).toHaveBeenCalledWith('/admin/'));
		expect(onperms).not.toHaveBeenCalled();
	});

	it('lets no write leave once another person is known: what waits for the page’s leaving goes nowhere', async () => {
		vi.stubGlobal('location', { ...window.location, assign: vi.fn() });
		vi.mocked(me).mockResolvedValue({ sub: 'u2', username: 'reza', perms: [] });
		show();
		await write('/v1/studio/1');
		await signIn();
		await waitFor(() => expect(location.assign).toHaveBeenCalled());
		// The studio sends what is waiting as the page is left.
		await write('/v1/studio/1');
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('lets no write leave while the window is open: the cookie may already be another person’s', async () => {
		show();
		await write();
		await screen.findByRole('dialog');
		await write();
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('after «later», typing on does not bring it back: only a press on a button does', async () => {
		show();
		const field = document.body.appendChild(document.createElement('textarea'));
		await write();
		await fireEvent.click(await screen.findByRole('button', { name: LOGIN.later }));
		await waitFor(() => expect(window_()).toBeNull());
		await fireEvent.keyDown(field, { key: 'ا' });
		await fireEvent.pointerDown(field);
		await write();
		await new Promise((r) => setTimeout(r, 20));
		expect(window_()).toBeNull();
		field.remove();
	});

	it('on a page that saves by itself: says so without a button, and has it try once when the same person is back', async () => {
		vi.mocked(me).mockResolvedValue({ sub: 'u1', username: 'sara', perms: [] });
		const self = vi.fn();
		signInAgain.self = self;
		show();
		await write();
		expect(await screen.findByRole('dialog')).toHaveTextContent(LOGIN.againSelf);
		expect(screen.getByRole('dialog')).not.toHaveTextContent(LOGIN.againText);
		await signIn();
		await waitFor(() => expect(self).toHaveBeenCalledTimes(1));
		expect(toasts.items.map((t) => t.text)).not.toContain(LOGIN.againDone);
	});

	it('holds a write pressed while it is still asking who came back', async () => {
		let answer_!: (v: Awaited<ReturnType<typeof me>>) => void;
		vi.mocked(me).mockReturnValue(new Promise((r) => (answer_ = r)));
		vi.stubGlobal('fetch', answer(204));
		show();
		await fireEvent(window, new Event('focus'));
		const sent = write();
		await new Promise((r) => setTimeout(r, 20));
		expect(fetch).not.toHaveBeenCalled();
		answer_({ sub: 'u1', username: 'sara', perms: [] });
		await sent;
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('and drops it when another person came back', async () => {
		vi.stubGlobal('location', { ...window.location, assign: vi.fn() });
		vi.mocked(me).mockResolvedValue({ sub: 'u2', username: 'reza', perms: [] });
		show();
		await fireEvent(window, new Event('focus'));
		await write();
		expect(fetch).not.toHaveBeenCalled();
	});

});
