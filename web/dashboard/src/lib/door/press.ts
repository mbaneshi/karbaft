import { runCommand } from '$lib/api/commands';
import { Problem, type Asked } from '$lib/api/core';

export interface Call {
	name: string;
	input: unknown;
}

/**
 * One request at the door (docs/door-asks.md). Without `confirm` a command that asks runs
 * nothing and answers with its question, which comes back here. With the `confirm` of what
 * the person was shown it runs, unless that has changed since: then the new question comes
 * back, to be shown and answered again. Nothing here ever answers by itself.
 */
export async function press({ name, input }: Call, confirm?: string): Promise<Asked | null> {
	try {
		await runCommand(name, input, { confirm });
		return null;
	} catch (e) {
		if (e instanceof Problem && e.code === 'command.confirmation_needed' && e.asked) return e.asked;
		throw e;
	}
}
