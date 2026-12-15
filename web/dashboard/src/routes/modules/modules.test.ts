import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as mods from '$lib/api/modules';
import * as cmds from '$lib/api/commands';
import { MODULES } from '$lib/messages/modules';
import type { ModuleInfo } from '$lib/types';
import Page from './+page.svelte';

const mod = (id: string, label: string, enabled: boolean): ModuleInfo => ({
	id,
	label,
	enabled,
	version: '0.1.0',
	reason: null,
	entities: [],
	settings: []
});

beforeEach(() => vi.resetAllMocks());

describe('site features page (#366)', () => {
	it('lists the switchable modules, never the kernel, and the control room only where it is on', async () => {
		vi.mocked(mods.modules).mockResolvedValue([
			mod('site', 'سایت', true),
			mod('leads', 'سرنخ‌ها', true),
			mod('crm', 'مشتریان', false),
			mod('fleet', 'ناوگان', false)
		]);
		render(Page);
		expect(await screen.findByRole('switch', { name: 'سرنخ‌ها' })).toHaveAttribute('aria-checked', 'true');
		expect(screen.getByRole('switch', { name: 'مشتریان' })).toHaveAttribute('aria-checked', 'false');
		expect(screen.queryByRole('switch', { name: 'سایت' })).toBeNull();
		expect(screen.queryByRole('switch', { name: 'ناوگان' })).toBeNull();
		expect(screen.getByText(MODULES.about.crm)).toBeInTheDocument();
	});

	it('switches a module through the command, then reloads for the new menu', async () => {
		vi.mocked(mods.modules).mockResolvedValue([mod('crm', 'مشتریان', false)]);
		vi.mocked(cmds.runCommand).mockResolvedValue({ module: 'crm', enabled: true });
		const reload = vi.fn();
		render(Page, { reload });
		await fireEvent.click(await screen.findByRole('switch', { name: 'مشتریان' }));
		expect(cmds.runCommand).toHaveBeenCalledWith('modules.set_enabled', { module: 'crm', enabled: true });
		await waitFor(() => expect(reload).toHaveBeenCalled());
		expect(screen.getByRole('status')).toHaveTextContent(MODULES.switched('مشتریان', true));
	});
});
