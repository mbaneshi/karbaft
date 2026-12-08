import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', async (orig) => ({ ...(await orig<typeof import('$lib/api/commands')>()), runCommand: vi.fn() }));
import * as api from '$lib/api/commands';
import BaleLink from './BaleLink.svelte';
import { SETTINGS } from '$lib/messages/settings';

const UI = {
	baleGetCode: SETTINGS.bale.getCode,
	baleSendCode: SETTINGS.bale.sendCode,
	baleLinked: SETTINGS.bale.linked,
	baleUnlink: SETTINGS.bale.unlink
};
import { bound } from '$lib/testing/reactive.svelte';

beforeEach(() => vi.resetAllMocks());

describe('BaleLink', () => {
	it('requests a code and shows the 6 digits', async () => {
		vi.mocked(api.runCommand).mockResolvedValue({
			code: '123456',
			expires_at: new Date(Date.now() + 600_000).toISOString()
		});
		render(BaleLink, { id: 'b', label: 'بله', value: null });
		await fireEvent.click(screen.getByRole('button', { name: UI.baleGetCode }));
		expect(await screen.findByText('123456')).toBeInTheDocument();
		expect(api.runCommand).toHaveBeenCalledWith('notify.link_code', {});
		expect(screen.getByText(UI.baleSendCode)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SETTINGS.bale.copy })).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SETTINGS.bale.newCode })).toBeInTheDocument();
	});

	it('copies the code and says so', async () => {
		const writeText = vi.fn().mockResolvedValue(undefined);
		Object.assign(navigator, { clipboard: { writeText } });
		vi.mocked(api.runCommand).mockResolvedValue({ code: '654321', expires_at: new Date(Date.now() + 600_000).toISOString() });
		render(BaleLink, { id: 'b', label: 'بله', value: null });
		await fireEvent.click(screen.getByRole('button', { name: UI.baleGetCode }));
		await fireEvent.click(await screen.findByRole('button', { name: SETTINGS.bale.copy }));
		expect(writeText).toHaveBeenCalledWith('654321');
	});

	it('shows a Persian error when the command fails', async () => {
		vi.mocked(api.runCommand).mockRejectedValue(new Error('x'));
		render(BaleLink, { id: 'b', label: 'بله', value: null });
		await fireEvent.click(screen.getByRole('button', { name: UI.baleGetCode }));
		expect(await screen.findByRole('alert')).toBeInTheDocument();
	});

	it('when linked shows the status and unlinks to null', async () => {
		const prop = bound<string | null, { id: string; label: string }>('99', { id: 'b', label: 'بله' });
		render(BaleLink, prop);
		expect(screen.getByText(UI.baleLinked)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: UI.baleUnlink }));
		expect(prop.value).toBeNull();
		expect(await screen.findByRole('button', { name: UI.baleGetCode })).toBeInTheDocument();
	});
});
