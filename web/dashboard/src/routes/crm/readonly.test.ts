import { render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import { settle } from '$lib/testing/drawing';
import type { ModuleInfo } from '$lib/types';
import Pipeline from './+page.svelte';
import FollowUps from './FollowUps.svelte';
import Import from './import/+page.svelte';
import { CRM } from './messages';

const locked = { feature: 'module:crm', unit: 'feature:module:crm', trial_available: false, readable: true };
const ent = (type: string) => ({ type, schema: { properties: {} } });
const crm = { id: 'crm', enabled: false, locked, entities: ['crm_business', 'crm_contact', 'crm_opportunity', 'crm_activity', 'crm_outreach', 'crm_outreach_settings'].map(ent) };
const work = { id: 'work', enabled: true, entities: [] };
const context = readOnlyContext();

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(mods.modules).mockResolvedValue([crm, work] as unknown as ModuleInfo[]);
	vi.mocked(entities.listEntities).mockImplementation((async (type: string) => ({
		items:
			type === 'crm_opportunity'
				? [{ id: 'o1', version: 1, data: { title: 'سایت کلینیک', stage: 'meeting', next_follow_up: '2020-01-01T06:00:00.000Z' } }]
				: type === 'work_task'
					? [{ id: 't1', version: 1, data: { title: 'تماس', due: '2020-01-01', state: 'open' } }]
					: [],
		next: null,
		ref_titles: {}
	})) as never);
});

describe('customers that may only be read', () => {
	it('show the pipeline with no card action and no new record', async () => {
		render(Pipeline, { context });
		await screen.findByTestId('opportunity');
		const names = reachable();
		for (const n of [CRM.newOpportunity, CRM.importAction, CRM.draftAction, CRM.logActivity, CRM.replyAction]) expect(names).not.toContain(n);
		expect(document.querySelector('[data-testid=opportunity] button, [data-testid=opportunity] select')).toBeNull();
	});

	it('list what is due with nothing to tick off', async () => {
		render(FollowUps, { context });
		await screen.findByText('تماس');
		expect(reachable()).toEqual([]);
	});

	/** The title may come before the page's body has: the body has once it asked what it shows. */
	const arrived = async () => {
		await waitFor(() => expect(mods.modules).toHaveBeenCalled());
		await settle();
	};

	it('offer the import to one who may write', async () => {
		render(Import);
		await arrived();
		expect(document.querySelector('input[type=file]')).not.toBeNull();
	});

	it('offer no import', async () => {
		render(Import, { context });
		await arrived();
		await screen.findByText(CRM.importTitle);
		expect(reachable()).toEqual([]);
		expect(document.querySelector('input[type=file]')).toBeNull();
	});
});
