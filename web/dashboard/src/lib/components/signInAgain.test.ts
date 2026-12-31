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

const answer = (status: number) => vi.fn(async () => new Response(status === 204 ? null : '{}', { status }));
const write = (path = '/v1/commands/x') => request('POST', path, {}).catch(() => {});
const window_ = () => screen.queryByRole('dialog');

beforeEach(() => {
	vi.clearAllMocks();
	sessionStorage.clear();
	signInAgain.open = false;
	signInAgain.sub = 'u1';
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
		render(SignInAgain);
		await Promise.all([write(), write()]);
		expect(await screen.findByRole('dialog')).toHaveTextContent(LOGIN.againText);
		expect(screen.getAllByRole('dialog')).toHaveLength(1);
	});

	it.each([
		['a read’s 401', () => request('GET', '/v1/x').catch(() => {})],
		['a question sent as a POST', () => request('POST', '/v1/x', {}, undefined, { read: true }).catch(() => {})],
		['the sign-in routes themselves', () => write('/v1/auth/password')]
	])('stays shut on %s', async (_w, ask) => {
		render(SignInAgain);
		await ask();
		await new Promise((r) => setTimeout(r, 20));
		expect(window_()).toBeNull();
	});

	it('closes when the same person signs in, and sends nothing by itself', async () => {
		vi.mocked(me).mockResolvedValue({ sub: 'u1', username: 'sara', perms: [] });
		render(SignInAgain);
		await write();
		await signIn();
		await waitFor(() => expect(window_()).toBeNull());
		expect(login).toHaveBeenCalledWith('sara', 'x');
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('loads the page anew for another person', async () => {
		const reload = vi.fn();
		vi.stubGlobal('location', { ...window.location, reload });
		vi.mocked(me).mockResolvedValue({ sub: 'u2', username: 'reza', perms: [] });
		render(SignInAgain);
		await write();
		await signIn();
		await waitFor(() => expect(reload).toHaveBeenCalled());
		expect(sessionStorage.getItem(OTHER_ACCOUNT)).toBe('1');
		expect(Object.keys(sessionStorage)).toEqual([OTHER_ACCOUNT]);
	});

	it('«later» closes it, and the next refused write opens it again', async () => {
		render(SignInAgain);
		await write();
		await fireEvent.click(await screen.findByRole('button', { name: LOGIN.later }));
		await waitFor(() => expect(window_()).toBeNull());
		await write();
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
	});
});
