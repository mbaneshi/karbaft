import { afterEach, describe, expect, it, vi } from 'vitest';
import { press } from './press';

const call = { name: 'content.post.send', input: { post_id: 'p', post_version: 2, again: false } };
const question = (confirm: string) =>
	new Response(
		JSON.stringify({ code: 'command.confirmation_needed', status: 409, preview: { after: { text: 'نمونه' } }, confirm }),
		{ status: 409 }
	);

afterEach(() => vi.unstubAllGlobals());

const server = (...answers: Response[]) => {
	const fetch = vi.fn<(url: string, init: RequestInit) => Promise<Response>>();
	for (const answer of answers) fetch.mockResolvedValueOnce(answer);
	vi.stubGlobal('fetch', fetch);
	return fetch;
};
const confirmSent = (init: RequestInit) => (init.headers as Record<string, string>)['x-karb-confirm'];

describe('at the door', () => {
	it('brings the question back and sends no confirm of its own', async () => {
		const fetch = server(question('a'));
		expect(await press(call)).toEqual({ confirm: 'a', preview: { after: { text: 'نمونه' } } });
		expect(fetch).toHaveBeenCalledTimes(1);
		expect(confirmSent(fetch.mock.calls[0][1])).toBeUndefined();
	});

	it('sends back the confirm that was shown', async () => {
		const fetch = server(new Response('{}', { status: 200 }));
		expect(await press(call, 'a')).toBeNull();
		expect(confirmSent(fetch.mock.calls[0][1])).toBe('a');
	});

	it('gives back a changed question and does not answer it by itself', async () => {
		const fetch = server(question('b'));
		expect((await press(call, 'a'))?.confirm).toBe('b');
		expect(fetch).toHaveBeenCalledTimes(1);
	});

	it('leaves every other refusal an error', async () => {
		server(new Response(JSON.stringify({ code: 'command.no_preview', detail: 'x' }), { status: 409 }));
		await expect(press(call, 'a')).rejects.toMatchObject({ code: 'command.no_preview' });
	});
});
