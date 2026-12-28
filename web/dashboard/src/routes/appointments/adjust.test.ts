import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn(async () => ({ provider_label: 'الطبيب' })) }));
import * as commands from '$lib/api/commands';
import { adjust } from './adjust';

describe("appointments' read of the site's provider word", () => {
	it('is marked { read: true }, so the shared answers do not count it as a write and forget the module list', async () => {
		// find_slots is a POST that only reads. Unmarked, every module-list load would count as a write
		// and drop the kept list at once: share-get would stop working and no other test would turn red.
		await adjust([{ id: 'appointments', enabled: true, entities: [] }] as never);
		expect(commands.runCommand).toHaveBeenCalledWith('appointment.find_slots', {}, { read: true });
	});

	it('asks nothing when the module is off', async () => {
		vi.mocked(commands.runCommand).mockClear();
		await adjust([{ id: 'appointments', enabled: false, entities: [] }] as never);
		expect(commands.runCommand).not.toHaveBeenCalled();
	});
});
