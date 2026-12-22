import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as commands from '$lib/api/commands';
import LeadNotes from './LeadNotes.svelte';

const note = (text: string) => ({ note: text, by: 'owner', at: '2026-12-22T09:00:00Z' });

beforeEach(() => {
	vi.mocked(commands.runCommand)
		.mockReset()
		.mockImplementation((async (name: string, input: { note?: string }) => (name === 'lead.note.list' ? { notes: [note('قدیمی')] } : note(input.note ?? ''))) as never);
});

describe('follow-up notes on a request', () => {
	it('lists them and adds one on top', async () => {
		render(LeadNotes, { id: 'l1' });
		await screen.findByText('قدیمی');
		await fireEvent.input(screen.getByLabelText('چه شد یا چه قراری گذاشتید'), { target: { value: 'تازه' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ثبت پیگیری' }));
		await waitFor(() => expect(screen.getAllByRole('listitem')[0].textContent).toContain('تازه'));
		expect(vi.mocked(commands.runCommand).mock.calls.at(-1)).toEqual(['lead.note.add', { lead: 'l1', note: 'تازه' }]);
	});

	it('shows nothing when the notes may not be read', async () => {
		vi.mocked(commands.runCommand).mockReset().mockRejectedValue(new Error('403'));
		render(LeadNotes, { id: 'l1' });
		await waitFor(() => expect(commands.runCommand).toHaveBeenCalled());
		expect(screen.queryByRole('heading')).toBeNull();
	});
});
