import { fireEvent, render, screen } from '@testing-library/svelte';
import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { request } from '$lib/api/core';
import ProgramNotice from '$lib/components/ProgramNotice.svelte';
import { PROGRAM } from '$lib/messages/program';
import { forgetProgram } from '$lib/program.svelte';

const answer = (program?: string, status = 200) =>
	new Response('{}', { status, headers: program ? { 'x-karb-program': program } : {} });

/** One answer of the server, from the program named. */
async function heard(program?: string, status = 200) {
	vi.stubGlobal('fetch', vi.fn().mockResolvedValue(answer(program, status)));
	await request('GET', '/v1/x').catch(() => {});
	flushSync();
}

afterEach(() => {
	forgetProgram();
	vi.unstubAllGlobals();
});

describe('the program is newer than the open page', () => {
	it('says nothing while the answers come from the same program', async () => {
		render(ProgramNotice);
		await heard('a1');
		await heard('a1');
		await heard(undefined);
		expect(screen.queryByText(PROGRAM.changed)).toBeNull();
	});

	it('puts the sentence into a region that was there before, so that it is read aloud', async () => {
		render(ProgramNotice);
		const region = screen.getByRole('status');
		expect(region.textContent?.trim()).toBe('');
		await heard('a1');
		await heard('b2');
		expect(screen.getByRole('status')).toBe(region);
		expect(region.textContent).toContain(PROGRAM.changed);
	});

	it('says it once after an upgrade, also when the answer is an error', async () => {
		render(ProgramNotice);
		await heard('a1');
		await heard('b2', 404);
		await heard('b2');
		expect(screen.getAllByText(PROGRAM.changed)).toHaveLength(1);
	});

	it('says the same when the program went back to an older one', async () => {
		render(ProgramNotice);
		await heard('b2');
		await heard('a1');
		expect(screen.getAllByText(PROGRAM.changed)).toHaveLength(1);
	});

	it('takes the sentence away when the program the page knows answers again', async () => {
		render(ProgramNotice);
		await heard('a1');
		await heard('b2');
		await heard(undefined);
		expect(screen.getAllByText(PROGRAM.changed)).toHaveLength(1);
		await heard('a1');
		expect(screen.queryByText(PROGRAM.changed)).toBeNull();
	});

	it('loads the page again only when the button is pressed', async () => {
		const reload = vi.fn();
		vi.stubGlobal('location', { ...window.location, reload });
		render(ProgramNotice);
		await heard('a1');
		vi.stubGlobal('location', { ...window.location, reload });
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue(answer('b2')));
		await request('GET', '/v1/x');
		flushSync();
		expect(reload).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: PROGRAM.load }));
		expect(reload).toHaveBeenCalledTimes(1);
	});
});
